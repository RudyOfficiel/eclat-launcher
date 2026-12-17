use std::path::Path;
use std::sync::Arc;

use core_minecraft::http_client;
use core_minecraft::install::{install_vanilla_from_urls, InstallProgress, InstallStage};
use core_minecraft::launch::read_version_json;
use core_minecraft::manifest::{ASSET_BASE_URL, VERSION_MANIFEST_URL};
use core_minecraft::maven::{is_native_classifier, maven_path, parse_maven_name};
use core_minecraft::rules::{native_classifier_matches, rules_allow, RuleContext};
use core_minecraft::version::Library;
use core_profiles::model::{LoaderKind, Profile};
use downloader::{DownloadProgress, DownloadTask, Downloader};
use eclat_core::{
    db::Database,
    error::EclatError,
    paths::{validate_file_component, validate_relative_path, AppPaths},
    versions::VersionStore,
};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::merge::build_merged_version;
use crate::meta::{
    fetch_loader_profile, fetch_loader_versions, is_supported, loader_label, pick_loader_version,
};
use crate::{loader_version_id, write_loader_marker};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderInstall {
    pub version_id: String,
    pub loader: LoaderKind,
    pub loader_version: String,
}

/// Installe la version Vanilla de base, puis le loader officiel, et écrit un
/// JSON de version fusionné directement lançable par le moteur existant.
#[allow(clippy::too_many_arguments)]
pub async fn install_loader_profile(
    paths: &AppPaths,
    db: &Database,
    profile: &Profile,
    custom_java: Option<&str>,
    concurrency: usize,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) -> Result<LoaderInstall, EclatError> {
    install_loader_profile_from_urls(
        paths,
        db,
        profile,
        custom_java,
        concurrency,
        VERSION_MANIFEST_URL,
        ASSET_BASE_URL,
        None,
        cancel,
        on_progress,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn install_loader_profile_from_urls(
    paths: &AppPaths,
    db: &Database,
    profile: &Profile,
    custom_java: Option<&str>,
    concurrency: usize,
    manifest_url: &str,
    asset_base_url: &str,
    meta_base_url: Option<&str>,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) -> Result<LoaderInstall, EclatError> {
    if !is_supported(profile.loader) {
        return Err(EclatError::Validation(format!(
            "Le loader {} n'est pas pris en charge. Choisis Fabric, Quilt, Forge ou NeoForge.",
            loader_label(profile.loader)
        )));
    }
    let mc_version = profile.mc_version.trim();
    validate_file_component(mc_version)?;
    if let Some(version) = &profile.loader_version {
        validate_file_component(version.trim())?;
    }

    emit(
        &on_progress,
        InstallStage::Preparing,
        &format!(
            "Installation de la version de base {mc_version} avant {}",
            loader_label(profile.loader)
        ),
        0,
        0,
        0,
        0,
    );
    let base_progress = progress_without_done(Arc::clone(&on_progress));
    let base_install = install_vanilla_from_urls(
        paths,
        db,
        mc_version,
        custom_java,
        concurrency,
        manifest_url,
        asset_base_url,
        cancel.clone(),
        base_progress,
    )
    .await?;

    let client = http_client()?;
    let loader_version = match &profile.loader_version {
        Some(version) => version.trim().to_string(),
        None => {
            emit(
                &on_progress,
                InstallStage::Preparing,
                &format!(
                    "Recherche de la version {} pour {mc_version}",
                    loader_label(profile.loader)
                ),
                0,
                0,
                0,
                0,
            );
            let versions =
                fetch_loader_versions(&client, profile.loader, mc_version, meta_base_url).await?;
            pick_loader_version(&versions)
                .map(|version| version.version.clone())
                .ok_or_else(|| {
                    EclatError::NotFound(format!(
                        "Aucune version de {} n'est disponible pour Minecraft {mc_version}.",
                        loader_label(profile.loader)
                    ))
                })?
        }
    };

    let base = read_version_json(paths, mc_version)?;
    if matches!(profile.loader, LoaderKind::Forge | LoaderKind::NeoForge) {
        return crate::installer::install_modern_loader(
            paths,
            db,
            profile,
            &base,
            &base_install.java,
            &loader_version,
            concurrency,
            cancel,
            on_progress,
        )
        .await;
    }

    emit(
        &on_progress,
        InstallStage::Preparing,
        &format!(
            "Lecture du profil {} {loader_version}",
            loader_label(profile.loader)
        ),
        0,
        0,
        0,
        0,
    );
    let loader_profile = fetch_loader_profile(
        &client,
        profile.loader,
        mc_version,
        &loader_version,
        meta_base_url,
    )
    .await?;
    let version_id = loader_version_id(profile, &loader_version);
    let merged = build_merged_version(&base, &loader_profile, &version_id)?;

    let mut tasks = library_tasks(paths, &merged.added_libraries)?;
    fill_missing_library_hashes(&client, &mut tasks).await?;
    let total = tasks.len();
    emit(
        &on_progress,
        InstallStage::Downloading,
        &format!(
            "Téléchargement des bibliothèques {} ({loader_version})",
            loader_label(profile.loader)
        ),
        0,
        total,
        0,
        0,
    );
    if !tasks.is_empty() {
        let downloader = Downloader::new(concurrency)?;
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
        InstallStage::Preparing,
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
    write_loader_marker(paths, profile, &loader_version, &version_id)?;

    emit(
        &on_progress,
        InstallStage::Done,
        &format!(
            "{} {loader_version} est prêt pour Minecraft {mc_version}",
            loader_label(profile.loader)
        ),
        0,
        0,
        0,
        0,
    );

    Ok(LoaderInstall {
        version_id,
        loader: profile.loader,
        loader_version,
    })
}

pub(crate) async fn fill_missing_library_hashes(
    client: &reqwest::Client,
    tasks: &mut [DownloadTask],
) -> Result<(), EclatError> {
    for task in tasks {
        if task.sha1.is_none() {
            task.sha1 = Some(
                fetch_sha1_sidecar(client, &task.url, "la bibliothèque du loader").await?,
            );
        }
    }
    Ok(())
}

pub(crate) async fn fetch_sha1_sidecar(
    client: &reqwest::Client,
    url: &str,
    label: &str,
) -> Result<String, EclatError> {
    let checksum_url = format!("{url}.sha1");
    downloader::validate_download_url(&checksum_url)?;
    let mut response = client.get(&checksum_url).send().await.map_err(|_| {
        EclatError::Internal(format!(
            "Impossible de vérifier l'empreinte SHA-1 de {label}."
        ))
    })?;
    if !response.status().is_success() {
        return Err(EclatError::Validation(format!(
            "L'empreinte SHA-1 de {label} est introuvable. Installation refusée par sécurité."
        )));
    }
    if response.content_length().is_some_and(|length| length > 1024) {
        return Err(EclatError::Validation(format!(
            "L'empreinte SHA-1 publiée pour {label} est invalide."
        )));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| {
        EclatError::Internal(format!(
            "Lecture de l'empreinte de {label} interrompue."
        ))
    })? {
        if bytes.len() + chunk.len() > 1024 {
            return Err(EclatError::Validation(format!(
                "L'empreinte SHA-1 publiée pour {label} est invalide."
            )));
        }
        bytes.extend_from_slice(&chunk);
    }
    let text = String::from_utf8_lossy(&bytes);
    let token = text.split_whitespace().next().unwrap_or("").trim();
    if token.len() == 40 && token.chars().all(|character| character.is_ascii_hexdigit()) {
        Ok(token.to_ascii_lowercase())
    } else {
        Err(EclatError::Validation(format!(
            "L'empreinte SHA-1 publiée pour {label} est invalide. Installation refusée."
        )))
    }
}

pub(crate) fn library_tasks(
    paths: &AppPaths,
    libraries: &[Library],
) -> Result<Vec<DownloadTask>, EclatError> {
    let mut tasks = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let context = RuleContext::current();
    for library in libraries {
        // Les profils Forge/NeoForge contiennent des bibliothèques propres à
        // d'autres OS ou architectures : ne télécharge que celles utiles ici.
        if !rules_allow(&library.rules, &context) {
            continue;
        }
        let name_classifier = parse_maven_name(&library.name).and_then(|coordinate| coordinate.classifier);
        if let Some(classifier) = name_classifier.as_deref() {
            if is_native_classifier(Some(classifier))
                && !native_classifier_matches(classifier, &context)
            {
                continue;
            }
        }
        let Some(downloads) = library.downloads.as_ref() else {
            continue;
        };
        if let Some(artifact) = downloads.artifact.as_ref() {
            add_library_task(paths, library, artifact, None, &mut seen, &mut tasks)?;
        }
        let mut classifiers: Vec<(&String, &core_minecraft::version::Artifact)> =
            downloads.classifiers.iter().collect();
        classifiers.sort_by(|left, right| left.0.cmp(right.0));
        for (classifier, artifact) in classifiers {
            if is_native_classifier(Some(classifier.as_str()))
                && !native_classifier_matches(classifier, &context)
            {
                continue;
            }
            add_library_task(
                paths,
                library,
                artifact,
                Some(classifier.as_str()),
                &mut seen,
                &mut tasks,
            )?;
        }
    }
    Ok(tasks)
}

fn add_library_task(
    paths: &AppPaths,
    library: &Library,
    artifact: &core_minecraft::version::Artifact,
    classifier: Option<&str>,
    seen: &mut std::collections::HashSet<std::path::PathBuf>,
    tasks: &mut Vec<DownloadTask>,
) -> Result<(), EclatError> {
    // Forge publie l'entrée du client patché sans URL : le fichier est
    // produit localement par l'installateur officiel.
    if artifact.url.trim().is_empty() {
        return Ok(());
    }
    downloader::validate_download_url(&artifact.url)?;
    if let Some(sha1) = artifact.sha1.as_deref() {
        if sha1.len() != 40 || !sha1.chars().all(|character| character.is_ascii_hexdigit()) {
            return Err(EclatError::Validation(format!(
                "La bibliothèque {} a une empreinte SHA-1 invalide.",
                library.name
            )));
        }
    }
    let relative = match &artifact.path {
        Some(path) => {
            validate_relative_path(path)?;
            path.clone()
        }
        None => {
            let mut coordinate =
                core_minecraft::maven::parse_maven_name(&library.name).ok_or_else(|| {
                    EclatError::Validation(format!(
                        "Coordonnées Maven invalides : {}",
                        library.name
                    ))
                })?;
            if let Some(classifier) = classifier {
                coordinate.classifier = Some(classifier.to_string());
            }
            let path = maven_path(&coordinate);
            validate_relative_path(&path)?;
            path
        }
    };
    let destination = paths.libraries_dir().join(&relative);
    if !seen.insert(destination.clone()) {
        return Ok(());
    }
    let label = match classifier {
        Some(classifier) => format!("Bibliothèque {} ({classifier})", library.name),
        None => format!("Bibliothèque {}", library.name),
    };
    tasks.push(DownloadTask {
        url: artifact.url.clone(),
        destination,
        sha1: artifact.sha1.clone(),
        size: artifact.size,
        label,
    });
    Ok(())
}

fn progress_without_done(
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) -> Arc<dyn Fn(InstallProgress) + Send + Sync> {
    Arc::new(move |progress: InstallProgress| {
        if progress.stage == InstallStage::Done {
            on_progress(InstallProgress {
                stage: InstallStage::Preparing,
                message: "Installation du loader".to_string(),
                current: 0,
                total: 0,
                bytes_downloaded: 0,
                bytes_total: 0,
            });
        } else {
            on_progress(progress);
        }
    })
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

pub(crate) async fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), EclatError> {
    let temporary = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    tokio::fs::write(&temporary, bytes).await?;
    let _ = tokio::fs::remove_file(&backup).await;
    let had_previous = path.exists();
    if had_previous {
        if tokio::fs::rename(path, &backup).await.is_err() {
            let _ = tokio::fs::remove_file(&temporary).await;
            return Err(EclatError::Internal(
                "Le fichier n'a pas pu être enregistré.".to_string(),
            ));
        }
    }
    if tokio::fs::rename(&temporary, path).await.is_err() {
        let _ = tokio::fs::remove_file(&temporary).await;
        if had_previous {
            let _ = tokio::fs::rename(&backup, path).await;
        }
        return Err(EclatError::Internal(
            "Le fichier n'a pas pu être enregistré.".to_string(),
        ));
    }
    let _ = tokio::fs::remove_file(&backup).await;
    Ok(())
}

pub(crate) fn copy_dir(source: &Path, destination: &Path) -> Result<(), EclatError> {
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
