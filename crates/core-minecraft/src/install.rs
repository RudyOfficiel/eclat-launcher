use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use core_java::{resolve_java, JavaInstallation};
use downloader::{DownloadProgress, DownloadTask, Downloader};
use eclat_core::{
    db::Database,
    error::EclatError,
    paths::{validate_relative_path, AppPaths},
    versions::{InstalledVersion, VersionStore},
};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::http_client;
use crate::manifest::{
    fetch_asset_index, fetch_manifest_from, fetch_version_json, find_version, ASSET_BASE_URL,
    VERSION_MANIFEST_URL,
};
use crate::maven::{maven_path, parse_maven_name};
use crate::rules::{rules_allow, OsName, RuleContext};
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
    )];

    let context = RuleContext::current();
    let os_key = os_key(&context);
    let mut native_jars: Vec<(PathBuf, Vec<String>)> = Vec::new();

    for library in &version.libraries {
        if !rules_allow(&library.rules, &context) {
            continue;
        }
        if let Some(artifact) = library.resolved_artifact() {
            let path = artifact_path(&artifact, library, None)?;
            tasks.push(task_from_artifact(
                &artifact,
                paths.libraries_dir().join(path),
                &format!("Bibliothèque {}", library.name),
            ));
        }
        if library.is_native() {
            if let Some((artifact, classifier)) = library.resolved_native_artifact(os_key) {
                let path = artifact_path(&artifact, library, Some(&classifier))?;
                let destination = paths.libraries_dir().join(path);
                tasks.push(task_from_artifact(
                    &artifact,
                    destination.clone(),
                    &format!("Natives {}", library.name),
                ));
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
    let assets = fetch_asset_index(&client, asset_index).await?;
    let indexes_dir = paths.assets_dir().join("indexes");
    tokio::fs::create_dir_all(&indexes_dir).await?;
    write_atomic(
        &indexes_dir.join(format!("{}.json", asset_index.id)),
        &serde_json::to_vec(&assets)?,
    )
    .await?;
    for object in assets.objects.values() {
        if object.hash.len() < 2 {
            continue;
        }
        let prefix = &object.hash[..2];
        tasks.push(DownloadTask {
            url: format!("{asset_base_url}/{prefix}/{}", object.hash),
            destination: paths
                .assets_dir()
                .join("objects")
                .join(prefix)
                .join(&object.hash),
            sha1: Some(object.hash.clone()),
            size: Some(object.size),
            label: format!("Asset {}", &object.hash[..8.min(object.hash.len())]),
        });
    }

    if let Some(logging) = &version.logging {
        if let Some(client_logging) = &logging.client {
            tasks.push(DownloadTask {
                url: client_logging.file.url.clone(),
                destination: paths.log_configs_dir().join(&client_logging.file.id),
                sha1: Some(client_logging.file.sha1.clone()),
                size: Some(client_logging.file.size),
                label: "Configuration des logs".to_string(),
            });
        }
    }

    let tasks = dedupe_tasks(tasks);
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

fn task_from_artifact(artifact: &Artifact, destination: PathBuf, label: &str) -> DownloadTask {
    DownloadTask {
        url: artifact.url.clone(),
        destination,
        sha1: artifact.sha1.clone(),
        size: artifact.size,
        label: label.to_string(),
    }
}

fn dedupe_tasks(tasks: Vec<DownloadTask>) -> Vec<DownloadTask> {
    let mut seen = HashSet::new();
    tasks
        .into_iter()
        .filter(|task| seen.insert(task.destination.clone()))
        .collect()
}

async fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), EclatError> {
    let temporary = path.with_extension("json.tmp");
    tokio::fs::write(&temporary, bytes).await?;
    if path.exists() {
        tokio::fs::remove_file(path).await?;
    }
    tokio::fs::rename(&temporary, path).await?;
    Ok(())
}

fn extract_natives(jars: &[(PathBuf, Vec<String>)], destination: &Path) -> Result<(), EclatError> {
    if destination.exists() {
        std::fs::remove_dir_all(destination)?;
    }
    std::fs::create_dir_all(destination)?;

    for (jar, excludes) in jars {
        let file = std::fs::File::open(jar)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|error| EclatError::Internal(format!("Archive native illisible : {error}")))?;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).map_err(|error| {
                EclatError::Internal(format!("Archive native illisible : {error}"))
            })?;
            if entry.is_dir() {
                continue;
            }
            let Some(relative) = entry.enclosed_name() else {
                continue;
            };
            let name = relative.to_string_lossy().replace('\\', "/");
            if name.starts_with("META-INF/")
                || excludes.iter().any(|prefix| name.starts_with(prefix))
            {
                continue;
            }
            let output = destination.join(&relative);
            if let Some(parent) = output.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut target = std::fs::File::create(&output)?;
            std::io::copy(&mut entry, &mut target)?;
        }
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
}
