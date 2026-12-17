use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use core_java::{resolve_java, JavaInstallation};
use downloader::{DownloadProgress, DownloadTask, Downloader};
use eclat_core::{
    db::Database,
    error::EclatError,
    paths::{validate_file_component, validate_relative_path, AppPaths},
    versions::{InstalledVersion, VersionStore},
};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::{http_client, is_valid_sha1_hex};
use crate::manifest::{
    fetch_asset_index, fetch_manifest_from, fetch_version_json, find_version, ASSET_BASE_URL,
    VERSION_MANIFEST_URL,
};
use crate::maven::{maven_path, parse_maven_name};
use crate::maven::is_native_classifier;
use crate::rules::{
    native_classifier_matches, native_library_name_matches, rules_allow, OsArch, OsName, RuleContext,
};
use crate::version::{Artifact, Library};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallStage {
    Preparing,
    Downloading,
    Extracting,
    Java,
    Verifying,
    Done,
}

impl InstallStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Downloading => "downloading",
            Self::Extracting => "extracting",
            Self::Java => "java",
            Self::Verifying => "verifying",
            Self::Done => "done",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgress {
    pub stage: InstallStage,
    pub message: String,
    pub current: usize,
    pub total: usize,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub version: InstalledVersion,
    pub java: JavaInstallation,
    pub files: usize,
}

pub async fn install_vanilla(
    paths: &AppPaths,
    db: &Database,
    version_id: &str,
    custom_java: Option<&str>,
    concurrency: usize,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) -> Result<InstallReport, EclatError> {
    install_vanilla_from_urls(
        paths,
        db,
        version_id,
        custom_java,
        concurrency,
        VERSION_MANIFEST_URL,
        ASSET_BASE_URL,
        cancel,
        on_progress,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn install_vanilla_from_urls(
    paths: &AppPaths,
    db: &Database,
    version_id: &str,
    custom_java: Option<&str>,
    concurrency: usize,
    manifest_url: &str,
    asset_base_url: &str,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(InstallProgress) + Send + Sync>,
) -> Result<InstallReport, EclatError> {
    eclat_core::paths::validate_file_component(version_id)?;
    let client = http_client()?;

    emit(
        &on_progress,
        InstallStage::Preparing,
        "Lecture du manifeste Mojang",
        0,
        0,
        0,
        0,
    );
    let manifest = fetch_manifest_from(&client, manifest_url).await?;
    let summary = find_version(&manifest, version_id)?;

    emit(
        &on_progress,
        InstallStage::Preparing,
        "Téléchargement de la définition de version",
        0,
        0,
        0,
        0,
    );
    let version = fetch_version_json(&client, summary).await?;
    if version.id.trim() != version_id {
        return Err(EclatError::Validation(format!(
            "Le manifeste Mojang a renvoyé la version {} au lieu de {version_id}.",
            version.id
        )));
    }
    let version_dir = paths.version_dir(version_id)?;
    tokio::fs::create_dir_all(&version_dir).await?;
    write_atomic(
        &version_dir.join(format!("{version_id}.json")),
        &serde_json::to_vec_pretty(&version)?,
    )
    .await?;

    let client_artifact = version
        .downloads
        .as_ref()
        .and_then(|downloads| downloads.client.as_ref())
        .ok_or_else(|| {
            EclatError::Validation(format!(
                "La version {version_id} ne fournit pas de client téléchargeable."
            ))
        })?;
    let client_jar = version_dir.join(format!("{version_id}.jar"));
    let mut tasks = vec![task_from_artifact(
        client_artifact,
        client_jar,
        "Client Minecraft",
    )?];

    let context = RuleContext::current();
    let os_key = os_key(&context);
    let mut native_jars: Vec<(PathBuf, Vec<String>)> = Vec::new();

    for library in &version.libraries {
        if !rules_allow(&library.rules, &context) {
            continue;
        }
        // Les manifestes récents déclarent les natives Windows x64, arm64 et
        // x86 comme des bibliothèques séparées avec la même règle OS. Seule
        // celle de l'architecture du PC doit être téléchargée et extraite.
        if !native_library_name_matches(&library.name, &context) {
            continue;
        }
        if let Some(artifact) = library.resolved_artifact() {
            let path = artifact_path(&artifact, library, None)?;
            tasks.push(task_from_artifact(
                &artifact,
                paths.libraries_dir().join(path),
                &format!("Bibliothèque {}", library.name),
            )?);
        }
        if library.is_native() {
            if let Some((artifact, classifier)) = native_artifact_for_context(library, &context, os_key) {
                let path = artifact_path(&artifact, library, Some(&classifier))?;
                let destination = paths.libraries_dir().join(path);
                tasks.push(task_from_artifact(
                    &artifact,
                    destination.clone(),
                    &format!("Natives {}", library.name),
                )?);
                let excludes = library
                    .extract
                    .as_ref()
                    .map(|extract| extract.exclude.clone())
                    .unwrap_or_default();
                native_jars.push((destination, excludes));
            }
        }
    }

    let asset_index = version.asset_index.as_ref().ok_or_else(|| {
        EclatError::Validation(format!(
            "La version {version_id} ne fournit pas d'index d'assets."
        ))
    })?;
    emit(
        &on_progress,
        InstallStage::Preparing,
        "Lecture de l'index des assets",
        0,
        0,
        0,
        0,
    );
    validate_file_component(asset_index.id.trim())?;
    let assets = fetch_asset_index(&client, asset_index).await?;
    let indexes_dir = paths.assets_dir().join("indexes");
    tokio::fs::create_dir_all(&indexes_dir).await?;
    write_atomic(
        &indexes_dir.join(format!("{}.json", asset_index.id)),
        &serde_json::to_vec(&assets)?,
    )
    .await?;
    let mut seen_assets = HashSet::new();
    for object in assets.objects.values() {
        if !is_valid_sha1_hex(&object.hash) {
            return Err(EclatError::Validation(
                "L'index des assets contient une empreinte SHA-1 invalide.".to_string(),
            ));
        }
        let hash = object.hash.to_ascii_lowercase();
        if !seen_assets.insert(hash.clone()) {
            continue;
        }
        let prefix = &hash[..2];
        tasks.push(DownloadTask {
            url: format!("{asset_base_url}/{prefix}/{hash}"),
            destination: paths
                .assets_dir()
                .join("objects")
                .join(prefix)
                .join(&hash),
            sha1: Some(hash.clone()),
            size: Some(object.size),
            label: format!("Asset {}", &hash[..8]),
        });
    }

    if let Some(logging) = &version.logging {
        if let Some(client_logging) = &logging.client {
            validate_file_component(client_logging.file.id.trim())?;
            if !is_valid_sha1_hex(&client_logging.file.sha1) {
                return Err(EclatError::Validation(
                    "La configuration des logs a une empreinte SHA-1 invalide.".to_string(),
                ));
            }
            tasks.push(DownloadTask {
                url: client_logging.file.url.clone(),
                destination: paths.log_configs_dir().join(&client_logging.file.id),
                sha1: Some(client_logging.file.sha1.clone()),
                size: Some(client_logging.file.size),
                label: "Configuration des logs".to_string(),
            });
        }
    }

    let tasks = dedupe_tasks(tasks)?;
    let total = tasks.len();
    let bytes_total: u64 = tasks.iter().filter_map(|task| task.size).sum();
    emit(
        &on_progress,
        InstallStage::Downloading,
        "Téléchargement des fichiers Minecraft",
        0,
        total,
        0,
        bytes_total,
    );

    let downloader = Downloader::new(concurrency)?;
    let progress = Arc::clone(&on_progress);
    downloader
        .download_all(
            tasks,
            cancel.clone(),
            Arc::new(move |progress_update: DownloadProgress| {
                progress(InstallProgress {
                    stage: InstallStage::Downloading,
                    message: progress_update.current_label,
                    current: progress_update.completed_files,
                    total: progress_update.total_files,
                    bytes_downloaded: progress_update.bytes_downloaded,
                    bytes_total: progress_update.bytes_total,
                });
            }),
        )
        .await?;

    emit(
        &on_progress,
        InstallStage::Extracting,
        "Extraction des bibliothèques natives",
        0,
        native_jars.len(),
        0,
        0,
    );
    let natives_dir = paths.natives_dir(version_id)?;
    let native_jars_for_task = native_jars.clone();
    let natives_for_task = natives_dir.clone();
    tokio::task::spawn_blocking(move || extract_natives(&native_jars_for_task, &natives_for_task))
        .await
        .map_err(|error| EclatError::Internal(format!("Extraction interrompue : {error}")))??;

    for subdirectory in ["java", "jna", "lwjgl", "netty"] {
        tokio::fs::create_dir_all(natives_dir.join(subdirectory)).await?;
    }

    let (component, major) = version
        .java_version
        .as_ref()
        .map(|java| (java.component.clone(), java.major_version))
        .unwrap_or_else(|| ("jre-legacy".to_string(), 8));
    emit(
        &on_progress,
        InstallStage::Java,
        "Préparation de Java",
        0,
        0,
        0,
        0,
    );
    let java_progress = Arc::clone(&on_progress);
    let java = resolve_java(
        paths,
        custom_java,
        &component,
        major,
        cancel.clone(),
        Arc::new(move |progress_update: DownloadProgress| {
            java_progress(InstallProgress {
                stage: InstallStage::Java,
                message: progress_update.current_label,
                current: progress_update.completed_files,
                total: progress_update.total_files,
                bytes_downloaded: progress_update.bytes_downloaded,
                bytes_total: progress_update.bytes_total,
            });
        }),
    )
    .await?;

    emit(
        &on_progress,
        InstallStage::Verifying,
        "Vérification de l'installation",
        0,
        0,
        0,
        0,
    );
    let store = VersionStore::new(db);
    let installed = store.mark_installed(
        version_id,
        &version.version_type,
        Some(&component),
        Some(major),
    )?;

    emit(
        &on_progress,
        InstallStage::Done,
        "Installation terminée",
        total,
        total,
        0,
        0,
    );

    Ok(InstallReport {
        version: installed,
        java,
        files: total,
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

/// Sélectionne le classifieur natif correspondant à l'OS et à l'architecture.
/// Gère les anciens manifestes (`natives` + `classifiers`) comme les nouveaux
/// (`artifact` direct avec classifieur dans le nom Maven).
fn native_artifact_for_context(
    library: &Library,
    context: &RuleContext,
    os_key: &str,
) -> Option<(Artifact, String)> {
    if let Some(downloads) = library.downloads.as_ref() {
        if let Some(base) = library.natives.get(os_key) {
            let candidate = match context.arch {
                OsArch::Arm64 => format!("{base}-arm64"),
                OsArch::X86 => format!("{base}-x86"),
                OsArch::X86_64 => base.clone(),
            };
            let chosen = if downloads.classifiers.contains_key(&candidate) {
                candidate
            } else {
                base.clone()
            };
            if let Some(artifact) = downloads.classifiers.get(&chosen) {
                if native_classifier_matches(&chosen, context) {
                    return Some((artifact.clone(), chosen));
                }
                return None;
            }
        }
    }
    let coordinate = parse_maven_name(&library.name)?;
    let classifier = coordinate.classifier?;
    if !is_native_classifier(Some(&classifier)) || !native_classifier_matches(&classifier, context) {
        return None;
    }
    library
        .downloads
        .as_ref()
        .and_then(|downloads| downloads.artifact.clone())
        .map(|artifact| (artifact, classifier))
}

fn os_key(context: &RuleContext) -> &'static str {
    match context.os {
        OsName::Windows => "windows",
        OsName::MacOs => "osx",
        OsName::Linux => "linux",
    }
}

pub(crate) fn artifact_path(
    artifact: &Artifact,
    library: &Library,
    classifier_override: Option<&str>,
) -> Result<String, EclatError> {
    if let Some(path) = &artifact.path {
        validate_relative_path(path)?;
        return Ok(path.clone());
    }
    let mut coordinate = parse_maven_name(&library.name).ok_or_else(|| {
        EclatError::Validation(format!("Coordonnées Maven invalides : {}", library.name))
    })?;
    if let Some(classifier) = classifier_override {
        coordinate.classifier = Some(classifier.to_string());
    }
    let path = maven_path(&coordinate);
    validate_relative_path(&path)?;
    Ok(path)
}

fn task_from_artifact(
    artifact: &Artifact,
    destination: PathBuf,
    label: &str,
) -> Result<DownloadTask, EclatError> {
    downloader::validate_download_url(&artifact.url)?;
    let Some(sha1) = artifact.sha1.as_deref() else {
        return Err(EclatError::Validation(format!(
            "Le fichier {label} n'a pas d'empreinte SHA-1 dans les métadonnées Mojang."
        )));
    };
    if !is_valid_sha1_hex(sha1) {
        return Err(EclatError::Validation(format!(
            "Le fichier {label} a une empreinte SHA-1 invalide."
        )));
    }
    Ok(DownloadTask {
        url: artifact.url.clone(),
        destination,
        sha1: Some(sha1.to_ascii_lowercase()),
        size: artifact.size,
        label: label.to_string(),
    })
}

fn dedupe_tasks(tasks: Vec<DownloadTask>) -> Result<Vec<DownloadTask>, EclatError> {
    let mut order: Vec<DownloadTask> = Vec::new();
    let mut positions: std::collections::HashMap<PathBuf, usize> =
        std::collections::HashMap::new();
    for task in tasks {
        if let Some(&index) = positions.get(&task.destination) {
            let existing = &mut order[index];
            match (&existing.sha1, &task.sha1) {
                (Some(left), Some(right)) if !left.eq_ignore_ascii_case(right) => {
                    return Err(EclatError::Validation(
                        "Deux fichiers différents visent le même emplacement.".to_string(),
                    ));
                }
                (None, Some(_)) => *existing = task,
                _ => {}
            }
        } else {
            positions.insert(task.destination.clone(), order.len());
            order.push(task);
        }
    }
    Ok(order)
}

async fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), EclatError> {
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

const MAX_NATIVE_ENTRIES: usize = 20_000;
const MAX_NATIVE_BYTES: u64 = 1024 * 1024 * 1024;

fn is_native_binary(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".dll") || lower.ends_with(".so") || lower.ends_with(".dylib")
}

fn extract_natives(jars: &[(PathBuf, Vec<String>)], destination: &Path) -> Result<(), EclatError> {
    let parent = destination.parent().ok_or_else(|| {
        EclatError::Internal("Dossier natifs invalide.".to_string())
    })?;
    let file_name = destination
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("natives");
    let temporary = parent.join(format!("{file_name}.extracting"));
    let backup = parent.join(format!("{file_name}.old"));
    let _ = std::fs::remove_dir_all(&temporary);
    let _ = std::fs::remove_dir_all(&backup);
    std::fs::create_dir_all(&temporary)?;

    let result = (|| -> Result<(), EclatError> {
        let mut total_bytes = 0u64;
        for (jar, excludes) in jars {
            let file = std::fs::File::open(jar)?;
            let mut archive = zip::ZipArchive::new(file)
                .map_err(|_| EclatError::Internal("Archive native illisible.".to_string()))?;
            if archive.len() > MAX_NATIVE_ENTRIES {
                return Err(EclatError::Validation(
                    "Une archive native contient trop de fichiers.".to_string(),
                ));
            }
            for index in 0..archive.len() {
                let mut entry = archive.by_index(index).map_err(|_| {
                    EclatError::Internal("Archive native illisible.".to_string())
                })?;
                if entry.is_dir() {
                    continue;
                }
                if entry
                    .unix_mode()
                    .is_some_and(|mode| mode & 0o170000 == 0o120000)
                {
                    continue;
                }
                let Some(relative) = entry.enclosed_name() else {
                    continue;
                };
                for component in relative.components() {
                    let std::path::Component::Normal(value) = component else {
                        return Err(EclatError::Validation(
                            "Une archive native contient un chemin interdit.".to_string(),
                        ));
                    };
                    let Some(text) = value.to_str() else {
                        return Err(EclatError::Validation(
                            "Une archive native contient un nom interdit.".to_string(),
                        ));
                    };
                    validate_file_component(text)?;
                }
                let name = relative.to_string_lossy().replace('\\', "/");
                if name.starts_with("META-INF/")
                    || excludes.iter().any(|prefix| name.starts_with(prefix))
                {
                    continue;
                }
                let output = temporary.join(&relative);
                if let Some(parent) = output.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut target = std::fs::File::create(&output)?;
                let mut buffer = [0u8; 64 * 1024];
                loop {
                    let read = std::io::Read::read(&mut entry, &mut buffer)
                        .map_err(|_| EclatError::Internal("Archive native illisible.".to_string()))?;
                    if read == 0 {
                        break;
                    }
                    total_bytes = total_bytes.saturating_add(read as u64);
                    if total_bytes > MAX_NATIVE_BYTES {
                        return Err(EclatError::Validation(
                            "Les bibliothèques natives dépassent la taille autorisée.".to_string(),
                        ));
                    }
                    std::io::Write::write_all(&mut target, &buffer[..read])?;
                }
                drop(target);
                // Certaines versions récentes cherchent les DLL dans
                // natives/java : on y place aussi une copie à plat.
                if is_native_binary(&name) && !name.starts_with("java/") {
                    if let Some(file_name) = relative.file_name() {
                        let flat_dir = temporary.join("java");
                        std::fs::create_dir_all(&flat_dir)?;
                        std::fs::copy(&output, flat_dir.join(file_name))?;
                    }
                }
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = std::fs::remove_dir_all(&temporary);
        return Err(error);
    }

    let moved_old = if destination.exists() {
        std::fs::rename(destination, &backup).map_err(|_| {
            let _ = std::fs::remove_dir_all(&temporary);
            EclatError::Internal(
                "Les bibliothèques natives n'ont pas pu être remplacées.".to_string(),
            )
        })?;
        true
    } else {
        false
    };
    if std::fs::rename(&temporary, destination).is_err() {
        let _ = std::fs::remove_dir_all(&temporary);
        if moved_old {
            let _ = std::fs::rename(&backup, destination);
        }
        return Err(EclatError::Internal(
            "Les bibliothèques natives n'ont pas pu être enregistrées.".to_string(),
        ));
    }
    if moved_old {
        let _ = std::fs::remove_dir_all(&backup);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_artifact_paths_outside_the_library_root() {
        let library = Library {
            name: "org.example:test:1.0".to_string(),
            downloads: None,
            rules: Vec::new(),
            natives: Default::default(),
            extract: None,
        };
        let artifact = Artifact {
            path: Some("../escape.jar".to_string()),
            sha1: None,
            size: None,
            url: "https://example.invalid/escape.jar".to_string(),
        };
        assert!(artifact_path(&artifact, &library, None).is_err());
    }

    #[test]
    fn extracts_natives_and_skips_metadata() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let directory = tempfile::tempdir().expect("temp dir");
        let jar = directory.path().join("native.jar");
        {
            let file = std::fs::File::create(&jar).expect("jar");
            let mut writer = zip::ZipWriter::new(file);
            let options = SimpleFileOptions::default();
            writer
                .start_file("META-INF/MANIFEST.MF", options)
                .expect("meta");
            writer.write_all(b"ignored").expect("write");
            writer.start_file("lwjgl.dll", options).expect("dll");
            writer.write_all(b"native").expect("write");
            writer.finish().expect("finish");
        }

        let natives = directory.path().join("natives");
        extract_natives(&[(jar, Vec::new())], &natives).expect("extract");
        assert!(natives.join("lwjgl.dll").is_file());
        assert!(!natives.join("META-INF/MANIFEST.MF").exists());
    }

    #[test]
    fn keeps_only_the_matching_native_architecture_for_windows_x64() {
        let raw = include_str!("../tests/fixtures/26.4.json");
        let version: crate::version::VersionJson = serde_json::from_str(raw).expect("fixture");
        let context = RuleContext {
            os: OsName::Windows,
            arch: OsArch::X86_64,
            features: Default::default(),
        };
        let selected: Vec<&str> = version
            .libraries
            .iter()
            .filter(|library| {
                rules_allow(&library.rules, &context)
                    && native_library_name_matches(&library.name, &context)
            })
            .map(|library| library.name.as_str())
            .filter(|name| name.contains(":natives-") && name.contains("windows"))
            .collect();
        assert!(!selected.is_empty());
        assert!(selected
            .iter()
            .any(|name| name.ends_with(":natives-windows")));
        assert!(!selected.iter().any(|name| name.contains("arm64")));
        assert!(!selected.iter().any(|name| name.ends_with("-x86")));
        assert!(selected
            .iter()
            .all(|name| name.ends_with(":natives-windows")));

        let arm = RuleContext {
            os: OsName::Windows,
            arch: OsArch::Arm64,
            features: Default::default(),
        };
        let arm_selected: Vec<&str> = version
            .libraries
            .iter()
            .filter(|library| {
                rules_allow(&library.rules, &arm) && native_library_name_matches(&library.name, &arm)
            })
            .map(|library| library.name.as_str())
            .filter(|name| name.contains("natives-windows"))
            .collect();
        assert!(!arm_selected.is_empty());
        assert!(arm_selected.iter().all(|name| name.ends_with("-arm64")));
    }
}
