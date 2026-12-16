//! Installation de Forge et NeoForge avec leur installateur officiel.
//!
//! Le launcher télécharge l'installateur publié sur le dépôt Maven officiel,
//! vérifie son empreinte SHA-1, l'exécute avec le Java de la version Minecraft
//! (`--installClient`), puis fusionne le profil obtenu avec la version Vanilla
//! pour produire un JSON directement lançable par le moteur existant.

use std::collections::VecDeque;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_java::JavaInstallation;
use core_minecraft::http_client;
use core_minecraft::install::{InstallProgress, InstallStage};
use core_minecraft::version::VersionJson;
use core_profiles::model::Profile;
use downloader::DownloadProgress;
use eclat_core::{
    db::Database,
    error::EclatError,
    paths::{validate_file_component, AppPaths},
    versions::VersionStore,
};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::sync::CancellationToken;

use crate::install::{copy_dir, library_tasks, write_atomic, LoaderInstall};
use crate::merge::build_merged_version;
use crate::meta::{installer_url, loader_label};
use crate::{loader_version_id, write_loader_marker};

#[allow(clippy::too_many_arguments)]
pub(crate) async fn install_modern_loader(
    paths: &AppPaths,
    db: &Database,
    profile: &Profile,
    base: &VersionJson,
    java: &JavaInstallation,
    loader_version: &str,
    concurrency: usize,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) -> Result<LoaderInstall, EclatError> {
    let loader_version = loader_version.trim();
    let mc_version = profile.mc_version.trim();
    validate_file_component(loader_version)?;
    validate_file_component(mc_version)?;
    let label = loader_label(profile.loader);
    let shared = paths.shared_dir();
    tokio::fs::create_dir_all(&shared).await?;
    ensure_launcher_profiles(&shared)?;

    let url = installer_url(profile.loader, mc_version, loader_version)?;
    let cache_dir = paths.cache_dir().join("loaders");
    tokio::fs::create_dir_all(&cache_dir).await?;
    let file_name = url
        .rsplit('/')
        .next()
        .unwrap_or("loader-installer.jar")
        .to_string();
    validate_file_component(&file_name)?;
    let installer_path = cache_dir.join(&file_name);

    emit(
        &on_progress,
        InstallStage::Preparing,
        &format!("Téléchargement de l'installateur {label} {loader_version}"),
        0,
        0,
        0,
        0,
    );
    let client = http_client()?;
    let expected_sha1 = fetch_expected_sha1(&client, &url).await;
    download_installer(&client, &url, &installer_path, expected_sha1.as_deref()).await?;

    emit(
        &on_progress,
        InstallStage::Preparing,
        &format!(
            "Installation de {label} {loader_version} avec Java {}",
            java.major
        ),
        0,
        0,
        0,
        0,
    );
    let cleanup = |path: &Path| {
        let path = path.to_path_buf();
        async move {
            let _ = tokio::fs::remove_file(path).await;
        }
    };
    if let Err(error) = run_installer(
        java,
        &installer_path,
        &shared,
        label,
        Arc::clone(&on_progress),
        cancel.clone(),
    )
    .await
    {
        if matches!(error, EclatError::Cancelled(_)) {
            cleanup(&installer_path).await;
        }
        return Err(error);
    }

    let loader_profile = match read_installer_version_json(&installer_path) {
        Ok(profile) => profile,
        Err(error) => {
            cleanup(&installer_path).await;
            return Err(error);
        }
    };
    let official_id = loader_profile
        .get("id")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            EclatError::Internal(format!(
                "L'installateur {label} n'indique pas l'identifiant de sa version."
            ))
        })?
        .to_string();
    validate_file_component(&official_id)?;
    if let Some(inherits) = loader_profile
        .get("inheritsFrom")
        .and_then(|value| value.as_str())
    {
        if inherits.trim() != mc_version {
            cleanup(&installer_path).await;
            return Err(EclatError::Validation(format!(
                "L'installateur {label} vise Minecraft {inherits}, pas {mc_version}."
            )));
        }
    }

    let version_id = loader_version_id(profile, loader_version);
    let merged = match build_merged_version(base, &loader_profile, &version_id) {
        Ok(merged) => merged,
        Err(error) => {
            cleanup(&installer_path).await;
            return Err(error);
        }
    };

    let tasks = library_tasks(paths, &merged.added_libraries)?;
    if !tasks.is_empty() {
        emit(
            &on_progress,
            InstallStage::Downloading,
            &format!("Vérification des bibliothèques {label} ({loader_version})"),
            0,
            tasks.len(),
            0,
            0,
        );
        let downloader = downloader::Downloader::new(concurrency)?;
        let download_progress = Arc::clone(&on_progress);
        downloader
            .download_all(
                tasks,
                cancel.clone(),
                Arc::new(move |update: DownloadProgress| {
                    download_progress(InstallProgress {
                        stage: InstallStage::Downloading,
                        message: update.current_label,
                        current: update.completed_files,
                        total: update.total_files,
                        bytes_downloaded: update.bytes_downloaded,
                        bytes_total: update.bytes_total,
                    });
                }),
            )
            .await?;
    }

    emit(
        &on_progress,
        InstallStage::Verifying,
        &format!("Préparation de {version_id}"),
        0,
        0,
        0,
        0,
    );
    let version_dir = paths.version_dir(&version_id)?;
    tokio::fs::create_dir_all(&version_dir).await?;
    write_atomic(
        &version_dir.join(format!("{version_id}.json")),
        &serde_json::to_vec_pretty(&merged.version).map_err(|error| {
            EclatError::Internal(format!("JSON de version illisible : {error}"))
        })?,
    )
    .await?;

    let base_dir = paths.version_dir(mc_version)?;
    let base_jar = base_dir.join(format!("{mc_version}.jar"));
    if !base_jar.is_file() {
        return Err(EclatError::NotFound(format!(
            "Le fichier client de Minecraft {mc_version} est absent. Réinstalle la version."
        )));
    }
    tokio::fs::copy(&base_jar, version_dir.join(format!("{version_id}.jar"))).await?;

    let base_natives = paths.natives_dir(mc_version)?;
    let loader_natives = paths.natives_dir(&version_id)?;
    if base_natives.is_dir() {
        let source = base_natives.clone();
        let destination = loader_natives.clone();
        tokio::task::spawn_blocking(move || copy_dir(&source, &destination))
            .await
            .map_err(|error| EclatError::Internal(format!("Copie interrompue : {error}")))??;
    }
    for subdirectory in ["java", "jna", "lwjgl", "netty"] {
        tokio::fs::create_dir_all(loader_natives.join(subdirectory)).await?;
    }

    emit(
        &on_progress,
        InstallStage::Verifying,
        "Vérification de l'installation du loader",
        0,
        0,
        0,
        0,
    );
    let (component, major) = base
        .java_version
        .as_ref()
        .map(|java| (java.component.clone(), java.major_version))
        .unwrap_or_else(|| ("jre-legacy".to_string(), 8));
    VersionStore::new(db).mark_installed(
        &version_id,
        &base.version_type,
        Some(&component),
        Some(major),
    )?;
    write_loader_marker(paths, profile, loader_version, &version_id)?;

    // La version intermédiaire créée par l'installateur officiel n'est plus
    // utile : Éclat lance sa version fusionnée. On retire aussi l'installateur
    // du cache, les bibliothèques restent dans le dossier partagé.
    if official_id != mc_version && official_id != version_id {
        if let Ok(official_dir) = paths.version_dir(&official_id) {
            if official_dir.is_dir() {
                let _ = tokio::fs::remove_dir_all(&official_dir).await;
            }
        }
    }
    cleanup(&installer_path).await;

    emit(
        &on_progress,
        InstallStage::Done,
        &format!("{label} {loader_version} est prêt pour Minecraft {mc_version}"),
        0,
        0,
        0,
        0,
    );

    Ok(LoaderInstall {
        version_id,
        loader: profile.loader,
        loader_version: loader_version.to_string(),
    })
}

fn ensure_launcher_profiles(shared: &Path) -> Result<(), EclatError> {
    let path = shared.join("launcher_profiles.json");
    if path.is_file() {
        return Ok(());
    }
    let minimal = serde_json::json!({
        "profiles": {},
        "selectedProfile": "",
        "clientToken": "",
        "launcherVersion": { "name": "Eclat Launcher", "format": 21 }
    });
    let bytes = serde_json::to_vec_pretty(&minimal).map_err(|error| {
        EclatError::Internal(format!("Profil de lancement illisible : {error}"))
    })?;
    std::fs::write(&path, bytes)?;
    Ok(())
}

async fn fetch_expected_sha1(client: &reqwest::Client, url: &str) -> Option<String> {
    let response = client.get(format!("{url}.sha1")).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let text = response.text().await.ok()?;
    let token = text.split_whitespace().next()?.trim();
    if token.len() == 40 && token.chars().all(|character| character.is_ascii_hexdigit()) {
        Some(token.to_ascii_lowercase())
    } else {
        None
    }
}

async fn download_installer(
    client: &reqwest::Client,
    url: &str,
    destination: &Path,
    expected_sha1: Option<&str>,
) -> Result<(), EclatError> {
    let response = client.get(url).send().await.map_err(|error| {
        EclatError::Internal(format!(
            "Téléchargement de l'installateur impossible : {error}"
        ))
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Le serveur de l'installateur a répondu {}.",
            status.as_u16()
        )));
    }
    let bytes = response.bytes().await.map_err(|error| {
        EclatError::Internal(format!(
            "Téléchargement de l'installateur interrompu : {error}"
        ))
    })?;
    if let Some(expected) = expected_sha1 {
        let mut hasher = Sha1::new();
        hasher.update(&bytes);
        let actual = hex::encode(hasher.finalize());
        if actual != expected {
            return Err(EclatError::Validation(format!(
                "L'installateur téléchargé est corrompu : son empreinte SHA-1 ({actual}) ne correspond pas à celle publiée ({expected})."
            )));
        }
    }
    tokio::fs::write(destination, &bytes).await?;
    Ok(())
}

async fn run_installer(
    java: &JavaInstallation,
    installer: &Path,
    shared: &Path,
    label: &'static str,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
    cancel: CancellationToken,
) -> Result<(), EclatError> {
    let mut command = tokio::process::Command::new(&java.path);
    command
        .arg("-Djava.awt.headless=true")
        .arg("-jar")
        .arg(installer)
        .arg("--installClient")
        .arg(shared)
        .current_dir(shared)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // L'installateur Java est un programme console : sans ce drapeau, Windows
    // ouvre une fenêtre de terminal vide pendant son exécution.
    #[cfg(windows)]
    {
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|error| {
        EclatError::Internal(format!(
            "Impossible de lancer l'installateur {label} avec Java ({} ) : {error}",
            java.path.display()
        ))
    })?;

    let tail = Arc::new(Mutex::new(VecDeque::<String>::new()));
    let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
    let stdout_task = child.stdout.take().map(|stdout| {
        tokio::spawn(pump_output(
            stdout,
            label,
            Arc::clone(&tail),
            Arc::clone(&last_emit),
            Arc::clone(&on_progress),
        ))
    });
    let stderr_task = child.stderr.take().map(|stderr| {
        tokio::spawn(pump_output(
            stderr,
            label,
            Arc::clone(&tail),
            Arc::clone(&last_emit),
            Arc::clone(&on_progress),
        ))
    });

    let status = tokio::select! {
        _ = cancel.cancelled() => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            if let Some(task) = stdout_task {
                task.abort();
            }
            if let Some(task) = stderr_task {
                task.abort();
            }
            return Err(EclatError::Cancelled("Installation annulée.".to_string()));
        }
        status = child.wait() => status.map_err(|error| {
            EclatError::Internal(format!(
                "Impossible de suivre l'installateur {label} : {error}"
            ))
        })?,
    };

    if let Some(task) = stdout_task {
        let _ = task.await;
    }
    if let Some(task) = stderr_task {
        let _ = task.await;
    }

    if !status.success() {
        let details = tail
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .rev()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join(" | ");
        eprintln!(
            "[Éclat] L'installateur {label} a échoué (code {:?}) : {details}",
            status.code()
        );
        let lower = details.to_lowercase();
        let has = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));
        let cause = if has(&[
            "outofmemoryerror",
            "could not reserve enough space",
            "java heap space",
        ]) {
            "Pas assez de mémoire pour lancer l'installateur. Ferme des applications, puis réessaie."
        } else if has(&["unsupportedclassversionerror", "class file version"]) {
            "La version de Java est trop ancienne pour cet installateur. Laisse le champ Java vide dans Paramètres pour qu'Éclat télécharge la bonne version."
        } else if has(&[
            "unknownhostexception",
            "connectexception",
            "sockettimeoutexception",
            "network is unreachable",
            "connection reset",
        ]) {
            "L'installateur n'a pas pu accéder à Internet. Vérifie ta connexion, puis réessaie."
        } else if has(&[
            "accessdeniedexception",
            "permission denied",
            "access is denied",
        ]) {
            "Windows a refusé l'accès à un fichier pendant l'installation. Ferme le programme qui l'utilise, puis réessaie."
        } else if has(&[
            "unable to access jarfile",
            "nosuchfileexception",
            "filenotfoundexception",
            "no such file",
        ]) {
            "Un fichier nécessaire à l'installateur est introuvable. Réinstalle la version depuis l'onglet Versions, puis réessaie."
        } else {
            "Vérifie l'espace disque et ta connexion Internet, puis réessaie."
        };
        return Err(EclatError::Internal(format!(
            "L'installateur {label} n'a pas pu terminer. {cause}"
        )));
    }
    Ok(())
}

async fn pump_output<R: tokio::io::AsyncRead + Unpin + Send + 'static>(
    reader: R,
    label: &'static str,
    tail: Arc<Mutex<VecDeque<String>>>,
    last_emit: Arc<Mutex<Instant>>,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) {
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        {
            let mut guard = tail.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.len() >= 12 {
                guard.pop_front();
            }
            guard.push_back(line.to_string());
        }
        let emit_now = {
            let mut last = last_emit
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if last.elapsed() >= Duration::from_millis(300) {
                *last = Instant::now();
                true
            } else {
                false
            }
        };
        if emit_now {
            let mut short: String = line.chars().take(120).collect();
            if line.chars().count() > 120 {
                short.push('…');
            }
            on_progress(InstallProgress {
                stage: InstallStage::Preparing,
                message: format!("{label} : {short}"),
                current: 0,
                total: 0,
                bytes_downloaded: 0,
                bytes_total: 0,
            });
        }
    }
}

fn read_installer_version_json(path: &Path) -> Result<serde_json::Value, EclatError> {
    use std::io::Read;
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| EclatError::Internal(format!("Installateur illisible : {error}")))?;
    let mut entry = archive.by_name("version.json").map_err(|error| {
        EclatError::Internal(format!(
            "L'installateur ne contient pas de profil de version : {error}"
        ))
    })?;
    let mut content = String::new();
    entry
        .read_to_string(&mut content)
        .map_err(|error| EclatError::Internal(format!("Profil de version illisible : {error}")))?;
    serde_json::from_str(&content)
        .map_err(|error| EclatError::Internal(format!("Profil de version illisible : {error}")))
}

fn emit(
    on_progress: &Arc<dyn Fn(InstallProgress) + Send + Sync>,
    stage: InstallStage,
    message: &str,
    current: usize,
    total: usize,
    bytes_downloaded: u64,
    bytes_total: u64,
) {
    on_progress(InstallProgress {
        stage,
        message: message.to_string(),
        current,
        total,
        bytes_downloaded,
        bytes_total,
    });
}
