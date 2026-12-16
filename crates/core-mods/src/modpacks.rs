//! Modpacks Modrinth (`.mrpack`) : recherche, téléchargement vérifié et
//! installation dans l'instance d'un profil.
//!
//! Le fichier principal `.mrpack` est vérifié par SHA-1, puis son index
//! `modrinth.index.json` est contrôlé avant toute écriture. Les fichiers
//! déclarés et les overrides (`overrides/` puis `client-overrides/`) sont
//! préparés dans un dossier de travail ; l'instance n'est modifiée qu'à la
//! fin, avec sauvegarde et retour arrière en cas d'échec. Un seul modpack est
//! suivi par version dans `.eclat-modpacks.json`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};

use core_profiles::model::{LoaderKind, Profile};
use downloader::{DownloadTask, Downloader};
use eclat_core::{
    error::EclatError,
    paths::{validate_file_component, validate_relative_path, AppPaths},
};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use tokio_util::sync::CancellationToken;

use crate::{
    clean_manifest_name, display_name, fetch_versions, pick_file, project_title, required_sha1,
    sha1_file, validate_mod_download_url, validate_modrinth_id, ModSearchResult, ModrinthClient,
    RawHashes, MAX_MANIFEST_BYTES,
};

pub const MODPACK_MANIFEST_FILE: &str = ".eclat-modpacks.json";
const MODPACK_MANIFEST_VERSION: u32 = 1;
const MAX_MODPACK_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_MODPACK_INDEX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_MODPACK_FILES: usize = 4000;
const MAX_MODPACK_FILE_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_MODPACK_TOTAL_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const MAX_OVERRIDE_ENTRIES: usize = 5000;
const MAX_OVERRIDE_ENTRY_BYTES: u64 = 512 * 1024 * 1024;
const MAX_OVERRIDE_TOTAL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 12_000;
const ALLOWED_PACK_HOSTS: [&str; 5] = [
    "cdn.modrinth.com",
    "cdn-raw.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "gitlab.com",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstalledModpackFile {
    pub path: String,
    pub sha1: String,
    pub size_bytes: u64,
    /// `download` pour un fichier de `files[]`, `override` pour un override.
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledModpack {
    pub project_id: String,
    pub version_id: String,
    pub name: String,
    pub version_number: String,
    pub filename: String,
    pub sha1: String,
    pub installed_at: String,
    pub game_version: String,
    pub loader: String,
    #[serde(default)]
    pub loader_version: Option<String>,
    #[serde(default)]
    pub files: Vec<InstalledModpackFile>,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModpackInstallReport {
    pub installed: InstalledModpack,
    pub downloaded_files: usize,
    pub skipped_files: usize,
    pub override_files: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModpackRemovalReport {
    pub removed: bool,
    pub removed_files: usize,
    pub kept_files: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ModpackManifest {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    modpack: Option<InstalledModpack>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawIndex {
    #[serde(default)]
    format_version: u32,
    #[serde(default)]
    game: String,
    #[serde(default)]
    version_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    files: Vec<RawPackFile>,
    #[serde(default)]
    dependencies: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPackFile {
    #[serde(default)]
    path: String,
    #[serde(default)]
    hashes: RawHashes,
    #[serde(default)]
    env: Option<RawEnv>,
    #[serde(default)]
    downloads: Vec<String>,
    #[serde(default)]
    file_size: u64,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct RawEnv {
    #[serde(default)]
    client: Option<String>,
}

struct StagingDir {
    path: PathBuf,
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[derive(Debug, Clone)]
struct PlannedDownload {
    path: String,
    key: String,
    url: String,
    sha1: String,
    size: u64,
}

#[derive(Debug, Clone)]
struct OverrideEntry {
    path: String,
    key: String,
    sha1: String,
    size_bytes: u64,
}

#[derive(Debug, Clone)]
struct FinalFile {
    path: String,
    key: String,
    sha1: String,
    size_bytes: u64,
    source: &'static str,
}

struct PendingOverride {
    index: usize,
    bucket: u8,
    path: String,
    key: String,
}

fn modpack_loader(loader: LoaderKind) -> Result<(&'static str, &'static str), EclatError> {
    match loader {
        LoaderKind::Fabric => Ok(("fabric", "fabric-loader")),
        LoaderKind::Quilt => Ok(("quilt", "quilt-loader")),
        LoaderKind::Forge => Ok(("forge", "forge")),
        LoaderKind::NeoForge => Ok(("neoforge", "neoforge")),
        LoaderKind::Vanilla => Err(EclatError::Validation(
            "Un modpack a besoin d'un loader : Fabric, Quilt, Forge ou NeoForge. Choisis une version avec un loader dans l'onglet Versions."
                .to_string(),
        )),
    }
}

fn loader_label(loader: LoaderKind) -> &'static str {
    match loader {
        LoaderKind::Fabric => "Fabric",
        LoaderKind::Quilt => "Quilt",
        LoaderKind::Forge => "Forge",
        LoaderKind::NeoForge => "NeoForge",
        LoaderKind::Vanilla => "Vanilla",
    }
}

fn clean_label(value: &str, fallback: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|character| !character.is_control())
        .take(256)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn build_modpack_facets(mc_version: &str, loader: &str) -> String {
    let facets = vec![
        vec!["project_type:modpack".to_string()],
        vec![format!("versions:{mc_version}")],
        vec![format!("categories:{loader}")],
    ];
    serde_json::to_string(&facets).unwrap_or_else(|_| "[]".to_string())
}

/// Recherche des modpacks compatibles avec une version et un loader.
pub async fn search_modpacks(
    api: &ModrinthClient,
    query: &str,
    mc_version: &str,
    loader: LoaderKind,
    offset: u32,
    limit: u32,
) -> Result<ModSearchResult, EclatError> {
    let (loader, _) = modpack_loader(loader)?;
    let version = mc_version.trim();
    if version.is_empty() {
        return Err(EclatError::Validation(
            "Choisis une version Minecraft avant de chercher des modpacks.".to_string(),
        ));
    }
    crate::search_projects(
        api,
        query,
        build_modpack_facets(version, loader),
        offset,
        limit,
    )
    .await
}

fn validate_pack_path(raw: &str) -> Result<String, EclatError> {
    let path = raw.trim();
    if path.is_empty() {
        return Err(EclatError::Validation(
            "Le modpack contient un chemin de fichier vide.".to_string(),
        ));
    }
    validate_relative_path(path).map_err(|error| {
        EclatError::Validation(format!(
            "Le modpack contient un chemin interdit ({raw}) : {error}"
        ))
    })?;
    for component in path.split('/') {
        if component.starts_with('.') {
            return Err(EclatError::Validation(format!(
                "Le modpack contient un chemin interdit : {raw}"
            )));
        }
    }
    Ok(path.to_string())
}

fn validate_pack_file_url(url: &str) -> Result<(), EclatError> {
    let parsed = reqwest::Url::parse(url).map_err(|_| {
        EclatError::Validation("L'adresse d'un fichier du modpack est invalide.".to_string())
    })?;
    let host = parsed.host_str().unwrap_or_default();
    if parsed.scheme() == "https" && parsed.port().is_none() && ALLOWED_PACK_HOSTS.contains(&host) {
        return Ok(());
    }
    if matches!(parsed.scheme(), "http" | "https")
        && matches!(host, "127.0.0.1" | "localhost" | "[::1]")
    {
        return Ok(());
    }
    Err(EclatError::Validation(format!(
        "L'adresse d'un fichier du modpack n'est pas autorisée ({host})."
    )))
}

fn dependency_string(index: &RawIndex, key: &str) -> Option<String> {
    match index.dependencies.get(key)? {
        serde_json::Value::String(value) => Some(value.clone()),
        serde_json::Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn create_staging(paths: &AppPaths) -> Result<StagingDir, EclatError> {
    let cache = paths.cache_dir();
    std::fs::create_dir_all(&cache)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = cache.join(format!("modpack-staging-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(path.join("files"))?;
    std::fs::create_dir_all(path.join("overrides"))?;
    std::fs::create_dir_all(path.join("backup"))?;
    Ok(StagingDir { path })
}

fn manifest_path(instance: &Path) -> PathBuf {
    instance.join(MODPACK_MANIFEST_FILE)
}

fn manifest_error() -> EclatError {
    EclatError::Validation(format!(
        "Le fichier {MODPACK_MANIFEST_FILE} est illisible. Répare-le ou supprime-le."
    ))
}

fn invalid_manifest_entry() -> EclatError {
    EclatError::Validation(format!(
        "Le fichier {MODPACK_MANIFEST_FILE} contient une entrée invalide."
    ))
}

fn is_valid_sha1(value: &str) -> bool {
    value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn validate_stored_modpack(modpack: &InstalledModpack) -> Result<(), EclatError> {
    validate_modrinth_id(&modpack.project_id).map_err(|_| invalid_manifest_entry())?;
    validate_modrinth_id(&modpack.version_id).map_err(|_| invalid_manifest_entry())?;
    if modpack.name.trim().is_empty()
        || modpack.name.chars().count() > 256
        || modpack.name.chars().any(char::is_control)
        || modpack.version_number.chars().count() > 256
        || modpack.version_number.chars().any(char::is_control)
        || modpack.game_version.trim().is_empty()
        || modpack.game_version.chars().count() > 128
        || modpack.game_version.chars().any(char::is_control)
        || !is_valid_sha1(&modpack.sha1)
        || !matches!(
            modpack.loader.as_str(),
            "fabric" | "quilt" | "forge" | "neoforge"
        )
        || modpack
            .loader_version
            .as_deref()
            .is_some_and(|value| value.chars().count() > 128 || value.chars().any(char::is_control))
        || chrono::DateTime::parse_from_rfc3339(modpack.installed_at.trim()).is_err()
    {
        return Err(invalid_manifest_entry());
    }
    validate_file_component(&modpack.filename).map_err(|_| invalid_manifest_entry())?;
    if modpack.files.len() > MAX_MODPACK_FILES {
        return Err(invalid_manifest_entry());
    }
    let mut keys = HashSet::new();
    for file in &modpack.files {
        validate_pack_path(&file.path).map_err(|_| invalid_manifest_entry())?;
        if !is_valid_sha1(&file.sha1)
            || !matches!(file.source.as_str(), "download" | "override")
            || file.size_bytes > MAX_MODPACK_FILE_BYTES
        {
            return Err(invalid_manifest_entry());
        }
        if !keys.insert(file.path.to_ascii_lowercase()) {
            return Err(invalid_manifest_entry());
        }
    }
    if has_path_conflict(keys.iter().map(String::as_str)) {
        return Err(invalid_manifest_entry());
    }
    Ok(())
}

fn read_modpack_manifest(instance: &Path) -> Result<ModpackManifest, EclatError> {
    let path = manifest_path(instance);
    if !path.is_file() {
        return Ok(ModpackManifest {
            version: MODPACK_MANIFEST_VERSION,
            modpack: None,
        });
    }
    if std::fs::metadata(&path)?.len() > MAX_MANIFEST_BYTES {
        return Err(EclatError::Validation(format!(
            "Le fichier {MODPACK_MANIFEST_FILE} est trop volumineux. Répare-le ou supprime-le."
        )));
    }
    let mut content = String::new();
    File::open(&path)
        .and_then(|mut file| file.read_to_string(&mut content))
        .map_err(|_| manifest_error())?;
    let mut manifest: ModpackManifest =
        serde_json::from_str(&content).map_err(|_| manifest_error())?;
    if let Some(modpack) = &manifest.modpack {
        validate_stored_modpack(modpack)?;
    }
    manifest.version = MODPACK_MANIFEST_VERSION;
    Ok(manifest)
}

fn write_modpack_manifest(instance: &Path, manifest: &ModpackManifest) -> Result<(), EclatError> {
    let path = manifest_path(instance);
    let temporary = instance.join(format!(
        "{MODPACK_MANIFEST_FILE}.tmp-{}",
        std::process::id()
    ));
    let backup = instance.join(format!(
        "{MODPACK_MANIFEST_FILE}.bak-{}",
        std::process::id()
    ));
    let bytes = serde_json::to_vec_pretty(manifest)?;
    std::fs::write(&temporary, bytes)?;
    let _ = std::fs::remove_file(&backup);
    let had_previous = path.exists();
    let failure = || {
        EclatError::Internal(
            "Le manifeste du modpack n'a pas pu être enregistré.".to_string(),
        )
    };
    if had_previous {
        if std::fs::rename(&path, &backup).is_err() {
            let _ = std::fs::remove_file(&temporary);
            return Err(failure());
        }
    }
    if std::fs::rename(&temporary, &path).is_err() {
        let _ = std::fs::remove_file(&temporary);
        if had_previous {
            let _ = std::fs::rename(&backup, &path);
        }
        return Err(failure());
    }
    if had_previous {
        let _ = std::fs::remove_file(&backup);
    }
    Ok(())
}

fn read_index(archive: &mut zip::ZipArchive<BufReader<File>>) -> Result<RawIndex, EclatError> {
    let entry = archive.by_name("modrinth.index.json").map_err(|_| {
        EclatError::Validation(
            "Ce fichier .mrpack ne contient pas de modrinth.index.json.".to_string(),
        )
    })?;
    if entry.size() > MAX_MODPACK_INDEX_BYTES {
        return Err(EclatError::Validation(
            "Le fichier modrinth.index.json du modpack est trop volumineux.".to_string(),
        ));
    }
    let mut bytes = Vec::new();
    entry
        .take(MAX_MODPACK_INDEX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| {
            EclatError::Validation("Le fichier modrinth.index.json est illisible.".to_string())
        })?;
    if bytes.len() as u64 > MAX_MODPACK_INDEX_BYTES {
        return Err(EclatError::Validation(
            "Le fichier modrinth.index.json du modpack est trop volumineux.".to_string(),
        ));
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| EclatError::Validation("Le fichier modrinth.index.json est invalide.".to_string()))
}

fn validate_index_header(index: &RawIndex) -> Result<(), EclatError> {
    if index.format_version != 1 {
        return Err(EclatError::Validation(format!(
            "Ce modpack utilise un format .mrpack non pris en charge (formatVersion {}). Seul le format 1 est accepté.",
            index.format_version
        )));
    }
    if index.game.trim() != "minecraft" {
        return Err(EclatError::Validation(
            "Ce modpack n'est pas prévu pour Minecraft.".to_string(),
        ));
    }
    Ok(())
}

fn plan_downloads(index: &RawIndex) -> Result<(Vec<PlannedDownload>, usize), EclatError> {
    if index.files.len() > MAX_MODPACK_FILES {
        return Err(EclatError::Validation(format!(
            "Ce modpack contient trop de fichiers à télécharger ({} au maximum).",
            MAX_MODPACK_FILES
        )));
    }
    let mut planned = Vec::new();
    let mut skipped = 0usize;
    let mut seen = HashSet::new();
    let mut total = 0u64;
    for file in &index.files {
        if let Some(env) = &file.env {
            if let Some(client) = env.client.as_deref() {
                match client.trim().to_ascii_lowercase().as_str() {
                    "unsupported" => {
                        skipped += 1;
                        continue;
                    }
                    "" | "required" | "optional" => {}
                    other => {
                        return Err(EclatError::Validation(format!(
                            "Le modpack déclare un environnement client inconnu ({other})."
                        )))
                    }
                }
            }
        }
        let path = validate_pack_path(&file.path)?;
        let key = path.to_ascii_lowercase();
        if !seen.insert(key.clone()) {
            return Err(EclatError::Validation(format!(
                "Le modpack contient deux fichiers au même emplacement : {path}."
            )));
        }
        let Some(sha1) = file.hashes.sha1.as_deref().map(str::trim) else {
            return Err(EclatError::Validation(format!(
                "Le modpack ne fournit pas d'empreinte SHA-1 pour {path}. Installation refusée par sécurité."
            )));
        };
        if !is_valid_sha1(sha1) {
            return Err(EclatError::Validation(format!(
                "L'empreinte SHA-1 de {path} est invalide. Installation refusée."
            )));
        }
        if file.file_size == 0 {
            return Err(EclatError::Validation(format!(
                "La taille déclarée pour {path} est invalide."
            )));
        }
        if file.file_size > MAX_MODPACK_FILE_BYTES {
            return Err(EclatError::Validation(format!(
                "Le fichier {path} dépasse la taille maximale autorisée."
            )));
        }
        total = total.saturating_add(file.file_size);
        if total > MAX_MODPACK_TOTAL_BYTES {
            return Err(EclatError::Validation(
                "Ce modpack dépasse la taille totale maximale autorisée.".to_string(),
            ));
        }
        let url = file
            .downloads
            .iter()
            .find(|candidate| validate_pack_file_url(candidate).is_ok())
            .cloned()
            .ok_or_else(|| {
                EclatError::Validation(format!(
                    "Le fichier {path} du modpack n'a pas d'adresse de téléchargement autorisée."
                ))
            })?;
        planned.push(PlannedDownload {
            path,
            key,
            url,
            sha1: sha1.to_ascii_lowercase(),
            size: file.file_size,
        });
    }
    Ok((planned, skipped))
}

fn copy_entry_limited<R: Read>(
    reader: &mut R,
    writer: &mut File,
    entry_limit: u64,
    total_limit: u64,
    total_used: &mut u64,
    hasher: &mut Sha1,
) -> Result<u64, EclatError> {
    let mut buffer = [0u8; 64 * 1024];
    let mut copied = 0u64;
    loop {
        let read = reader.read(&mut buffer).map_err(|_| {
            EclatError::Validation("Un fichier du modpack n'a pas pu être lu.".to_string())
        })?;
        if read == 0 {
            break;
        }
        copied = copied.saturating_add(read as u64);
        if copied > entry_limit {
            return Err(EclatError::Validation(
                "Un fichier du modpack est trop volumineux.".to_string(),
            ));
        }
        if total_used.saturating_add(read as u64) > total_limit {
            return Err(EclatError::Validation(
                "Les overrides du modpack dépassent la taille maximale autorisée.".to_string(),
            ));
        }
        writer.write_all(&buffer[..read]).map_err(|_| {
            EclatError::Internal("Un fichier du modpack n'a pas pu être écrit.".to_string())
        })?;
        hasher.update(&buffer[..read]);
        *total_used = total_used.saturating_add(read as u64);
    }
    Ok(copied)
}

fn enclosed_parts(
    enclosed: Option<PathBuf>,
) -> Result<Vec<String>, EclatError> {
    let Some(enclosed) = enclosed else {
        return Err(EclatError::Validation(
            "Le modpack contient un chemin interdit ou un nom réservé Windows.".to_string(),
        ));
    };
    let mut parts = Vec::new();
    for component in enclosed.components() {
        match component {
            Component::Normal(value) => match value.to_str() {
                Some(text) => parts.push(text.to_string()),
                None => {
                    return Err(EclatError::Validation(
                        "Le modpack contient un nom de fichier interdit.".to_string(),
                    ))
                }
            },
            _ => {
                return Err(EclatError::Validation(
                    "Le modpack contient un chemin interdit.".to_string(),
                ))
            }
        }
    }
    Ok(parts)
}

fn extract_overrides(
    archive: &mut zip::ZipArchive<BufReader<File>>,
    staging: &Path,
) -> Result<Vec<OverrideEntry>, EclatError> {
    let mut pending: Vec<PendingOverride> = Vec::new();
    let mut declared_bytes = 0u64;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|_| {
            EclatError::Internal("Le fichier du modpack n'a pas pu être lu.".to_string())
        })?;
        let parts = enclosed_parts(entry.enclosed_name())?;
        if parts.is_empty() {
            continue;
        }
        let bucket = match parts[0].as_str() {
            "overrides" => 0u8,
            "client-overrides" => 1u8,
            "server-overrides" => continue,
            _ => continue,
        };
        if parts.len() < 2 {
            continue;
        }
        let rel = parts[1..].join("/");
        let path = validate_pack_path(&rel)?;
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            return Err(EclatError::Validation(format!(
                "Le modpack contient un lien symbolique interdit : {path}."
            )));
        }
        if entry.is_dir() {
            continue;
        }
        if pending.len() >= MAX_OVERRIDE_ENTRIES {
            return Err(EclatError::Validation(
                "Ce modpack contient trop de fichiers dans ses overrides.".to_string(),
            ));
        }
        if entry.size() > MAX_OVERRIDE_ENTRY_BYTES {
            return Err(EclatError::Validation(format!(
                "L'override {path} du modpack est trop volumineux."
            )));
        }
        declared_bytes = declared_bytes.saturating_add(entry.size());
        if declared_bytes > MAX_OVERRIDE_TOTAL_BYTES {
            return Err(EclatError::Validation(
                "Les overrides du modpack dépassent la taille maximale autorisée.".to_string(),
            ));
        }
        pending.push(PendingOverride {
            index,
            bucket,
            key: path.to_ascii_lowercase(),
            path,
        });
    }

    // `overrides/` est appliqué en premier, `client-overrides/` gagne ensuite.
    pending.sort_by_key(|item| item.bucket);
    let mut overrides = Vec::with_capacity(pending.len());
    let mut total_actual = 0u64;
    for item in pending {
        let mut entry = archive.by_index(item.index).map_err(|_| {
            EclatError::Internal("Le fichier du modpack n'a pas pu être lu.".to_string())
        })?;
        let target = staging.join("overrides").join(&item.path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut output = File::create(&target)?;
        let mut hasher = Sha1::new();
        let size_bytes = copy_entry_limited(
            &mut entry,
            &mut output,
            MAX_OVERRIDE_ENTRY_BYTES,
            MAX_OVERRIDE_TOTAL_BYTES,
            &mut total_actual,
            &mut hasher,
        )?;
        output.flush()?;
        overrides.push(OverrideEntry {
            path: item.path,
            key: item.key,
            sha1: hex::encode(hasher.finalize()),
            size_bytes,
        });
    }
    Ok(overrides)
}

fn has_path_conflict<'a>(keys: impl Iterator<Item = &'a str>) -> bool {
    let keys: HashSet<&str> = keys.collect();
    for key in &keys {
        let parts: Vec<&str> = key.split('/').collect();
        let mut prefix = String::new();
        for (index, part) in parts.iter().enumerate().take(parts.len().saturating_sub(1)) {
            if index > 0 {
                prefix.push('/');
            }
            prefix.push_str(part);
            if keys.contains(prefix.as_str()) {
                return true;
            }
        }
    }
    false
}

fn relative_join(instance: &Path, relative: &str) -> PathBuf {
    let mut path = instance.to_path_buf();
    for part in relative.split('/') {
        path.push(part);
    }
    path
}

fn ensure_no_symlinks(instance: &Path, relative: &str) -> Result<(), EclatError> {
    if let Ok(metadata) = std::fs::symlink_metadata(instance) {
        if metadata.file_type().is_symlink() {
            return Err(EclatError::Validation(
                "Le dossier de l'instance est un lien symbolique : installation refusée."
                    .to_string(),
            ));
        }
    }
    let mut current = instance.to_path_buf();
    for part in relative.split('/') {
        current.push(part);
        if std::fs::symlink_metadata(&current)
            .map(|metadata| metadata.file_type().is_symlink())
            .unwrap_or(false)
        {
            return Err(EclatError::Validation(format!(
                "L'installation refuse de suivre un lien symbolique : {relative}."
            )));
        }
    }
    Ok(())
}

fn prune_empty_parents(instance: &Path, path: &Path) {
    let mut current = path.parent().map(Path::to_path_buf);
    while let Some(directory) = current {
        if directory == instance || !directory.starts_with(instance) {
            break;
        }
        let empty = std::fs::read_dir(&directory)
            .map(|mut entries| entries.next().is_none())
            .unwrap_or(false);
        if !empty {
            break;
        }
        if std::fs::remove_dir(&directory).is_err() {
            break;
        }
        current = directory.parent().map(Path::to_path_buf);
    }
}

enum AppliedChange {
    Created(PathBuf),
    Replaced { destination: PathBuf, backup: PathBuf },
    RemovedAncestor { original: PathBuf, backup: PathBuf },
}

fn rollback_changes(instance: &Path, applied: &mut Vec<AppliedChange>) {
    while let Some(change) = applied.pop() {
        match change {
            AppliedChange::Created(path) => {
                let _ = std::fs::remove_file(&path);
                prune_empty_parents(instance, &path);
            }
            AppliedChange::Replaced {
                destination,
                backup,
            } => {
                let _ = std::fs::remove_file(&destination);
                if let Some(parent) = destination.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::rename(&backup, &destination);
            }
            AppliedChange::RemovedAncestor { original, backup } => {
                if let Some(parent) = original.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::remove_dir(&original);
                let _ = std::fs::rename(&backup, &original);
            }
        }
    }
}

fn commit_modpack(
    instance: &Path,
    staging: &Path,
    files: &[FinalFile],
    previous: Option<&InstalledModpack>,
    manifest: &ModpackManifest,
) -> Result<(), EclatError> {
    std::fs::create_dir_all(instance)?;
    if let Ok(metadata) = std::fs::symlink_metadata(instance) {
        if metadata.file_type().is_symlink() {
            return Err(EclatError::Validation(
                "Le dossier de l'instance est un lien symbolique : installation refusée."
                    .to_string(),
            ));
        }
    }
    let previous_by_key: HashMap<String, &InstalledModpackFile> = previous
        .map(|modpack| {
            modpack
                .files
                .iter()
                .map(|file| (file.path.to_ascii_lowercase(), file))
                .collect()
        })
        .unwrap_or_default();

    // Première passe : tout est vérifié avant la moindre écriture.
    let mut planned_writes: Vec<(&FinalFile, PathBuf, PathBuf)> = Vec::with_capacity(files.len());
    let mut ancestor_removals: Vec<PathBuf> = Vec::new();
    let mut ancestor_set: HashSet<PathBuf> = HashSet::new();
    for file in files {
        ensure_no_symlinks(instance, &file.path)?;
        let destination = relative_join(instance, &file.path);
        if !destination.starts_with(instance) {
            return Err(EclatError::Validation(format!(
                "Le modpack contient un chemin interdit : {}.",
                file.path
            )));
        }
        let parts: Vec<&str> = file.path.split('/').collect();
        let mut current = instance.to_path_buf();
        for (index, part) in parts.iter().enumerate().take(parts.len().saturating_sub(1)) {
            current.push(part);
            match std::fs::symlink_metadata(&current) {
                Ok(metadata) if metadata.is_dir() => {}
                Ok(metadata) if metadata.is_file() => {
                    let prefix = parts[..=index].join("/");
                    let prefix_key = prefix.to_ascii_lowercase();
                    let removable = previous_by_key.get(&prefix_key).is_some_and(|entry| {
                        sha1_file(&current)
                            .map(|hash| hash.eq_ignore_ascii_case(&entry.sha1))
                            .unwrap_or(false)
                    });
                    if !removable {
                        return Err(EclatError::Validation(format!(
                            "Le fichier {prefix} gêne l'installation du modpack (dossier nécessaire pour {}). Supprime-le ou renomme-le avant de réessayer.",
                            file.path
                        )));
                    }
                    if ancestor_set.insert(current.clone()) {
                        ancestor_removals.push(current.clone());
                    }
                    break;
                }
                Ok(_) => {
                    return Err(EclatError::Validation(format!(
                        "Un élément incompatible existe à l'emplacement de {} dans la version.",
                        parts[..=index].join("/")
                    )))
                }
                Err(_) => break,
            }
        }
        match std::fs::symlink_metadata(&destination) {
            Ok(metadata) if metadata.is_dir() => {
                return Err(EclatError::Validation(format!(
                    "Un dossier existe déjà à l'emplacement du fichier {} du modpack. Supprime-le ou renomme-le avant d'installer ce modpack.",
                    file.path
                )))
            }
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => {
                return Err(EclatError::Validation(format!(
                    "Un élément incompatible existe à l'emplacement du fichier {} du modpack.",
                    file.path
                )))
            }
            Err(_) => {}
        }
        let staged = staging
            .join(if file.source == "override" {
                "overrides"
            } else {
                "files"
            })
            .join(&file.path);
        if !staged.is_file() {
            return Err(EclatError::Internal(format!(
                "Le fichier préparé pour {} est introuvable.",
                file.path
            )));
        }
        planned_writes.push((file, staged, destination));
    }

    let backup_dir = staging.join("backup");
    let mut applied: Vec<AppliedChange> = Vec::new();
    let apply_result: Result<(), EclatError> = (|| {
        for (counter, original) in ancestor_removals.iter().enumerate() {
            let backup = backup_dir.join(format!("ancestor-{counter}.bak"));
            if let Some(parent) = backup.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(original, &backup).map_err(|error| {
                EclatError::Internal(format!(
                    "Le fichier {} n'a pas pu être déplacé : {error}",
                    original.display()
                ))
            })?;
            applied.push(AppliedChange::RemovedAncestor {
                original: original.clone(),
                backup,
            });
        }
        for (counter, (file, staged, destination)) in planned_writes.iter().enumerate() {
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent)?;
            }
            if destination.is_file() {
                let backup = backup_dir.join(format!("file-{counter}.bak"));
                if let Some(parent) = backup.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::rename(destination, &backup).map_err(|error| {
                    EclatError::Internal(format!(
                        "Le fichier {} n'a pas pu être sauvegardé : {error}",
                        file.path
                    ))
                })?;
                if std::fs::rename(staged, destination).is_err() {
                    let _ = std::fs::rename(&backup, destination);
                    return Err(EclatError::Internal(format!(
                        "Le fichier {} n'a pas pu être installé.",
                        file.path
                    )));
                }
                applied.push(AppliedChange::Replaced {
                    destination: destination.clone(),
                    backup,
                });
            } else {
                if std::fs::rename(staged, destination).is_err() {
                    return Err(EclatError::Internal(format!(
                        "Le fichier {} n'a pas pu être installé.",
                        file.path
                    )));
                }
                applied.push(AppliedChange::Created(destination.clone()));
            }
        }
        Ok(())
    })();

    if let Err(error) = apply_result {
        rollback_changes(instance, &mut applied);
        return Err(error);
    }
    if let Err(error) = write_modpack_manifest(instance, manifest) {
        rollback_changes(instance, &mut applied);
        return Err(error);
    }
    Ok(())
}

/// Installe la dernière version compatible d'un modpack Modrinth dans
/// l'instance du profil sélectionné. Un seul modpack est accepté par version ;
/// réinstaller le même projet est permis.
pub async fn install_modpack(
    api: &ModrinthClient,
    paths: &AppPaths,
    profile: &Profile,
    project_id: &str,
) -> Result<ModpackInstallReport, EclatError> {
    let (loader, loader_dependency) = modpack_loader(profile.loader)?;
    let project_id = project_id.trim();
    validate_modrinth_id(project_id)?;
    let instance = paths.instance_dir(&profile.id)?;
    let mc_version = profile.mc_version.trim();
    if mc_version.is_empty() {
        return Err(EclatError::Validation(
            "Choisis une version Minecraft avant d'installer un modpack.".to_string(),
        ));
    }
    {
        let _guard = crate::lock_manifest();
        let manifest = read_modpack_manifest(&instance)?;
        if let Some(existing) = &manifest.modpack {
            if existing.project_id != project_id {
                return Err(EclatError::Validation(format!(
                    "Un autre modpack ({}) est déjà installé dans cette version. Supprime-le avant d'installer celui-ci.",
                    existing.name
                )));
            }
        }
    }

    let versions = fetch_versions(api, project_id, loader, mc_version).await?;
    let version = versions.into_iter().next().ok_or_else(|| {
        EclatError::Validation(format!(
            "Aucune version de ce modpack n'est publiée pour Minecraft {mc_version} avec {loader}."
        ))
    })?;
    validate_modrinth_id(&version.project_id)?;
    validate_modrinth_id(&version.id)?;
    if !version.loaders.is_empty() && !version.loaders.iter().any(|item| item == loader) {
        return Err(EclatError::Validation(format!(
            "Ce modpack ne déclare pas le loader {loader}."
        )));
    }
    let archive_file = pick_file(&version)?.clone();
    validate_file_component(&archive_file.filename)?;
    if !archive_file.filename.to_ascii_lowercase().ends_with(".mrpack") {
        return Err(EclatError::Validation(format!(
            "Le fichier principal de cette version n'est pas un modpack .mrpack ({}).",
            archive_file.filename
        )));
    }
    let archive_sha1 = required_sha1(&archive_file)?.to_ascii_lowercase();
    validate_mod_download_url(&archive_file.url)?;
    if archive_file.size > MAX_MODPACK_ARCHIVE_BYTES {
        return Err(EclatError::Validation(format!(
            "Le fichier {} dépasse la taille maximale autorisée pour un modpack.",
            archive_file.filename
        )));
    }

    let staging = create_staging(paths)?;
    let archive_path = staging.path.join("pack.mrpack");
    let downloader = Downloader::new(1)?;
    downloader
        .download_all(
            vec![DownloadTask {
                url: archive_file.url.clone(),
                destination: archive_path.clone(),
                sha1: Some(archive_sha1.clone()),
                size: if archive_file.size > 0 {
                    Some(archive_file.size)
                } else {
                    None
                },
                label: format!("{} ({})", project_id, archive_file.filename),
            }],
            CancellationToken::new(),
            std::sync::Arc::new(|_progress| {}),
        )
        .await?;
    let actual_archive = sha1_file(&archive_path)?;
    if !actual_archive.eq_ignore_ascii_case(&archive_sha1) {
        return Err(EclatError::Validation(format!(
            "Le fichier {} ne correspond pas à l'empreinte SHA-1 de Modrinth.",
            archive_file.filename
        )));
    }

    let file = File::open(&archive_path)?;
    let mut zip = zip::ZipArchive::new(BufReader::new(file)).map_err(|_| {
        EclatError::Validation("Le fichier .mrpack n'est pas une archive ZIP valide.".to_string())
    })?;
    if zip.len() > MAX_ZIP_ENTRIES {
        return Err(EclatError::Validation(
            "Ce modpack contient trop de fichiers dans son archive.".to_string(),
        ));
    }
    let index = read_index(&mut zip)?;
    validate_index_header(&index)?;
    let minecraft = dependency_string(&index, "minecraft").ok_or_else(|| {
        EclatError::Validation(
            "Le modpack ne déclare pas de version Minecraft (dépendance minecraft).".to_string(),
        )
    })?;
    if minecraft.trim() != mc_version {
        return Err(EclatError::Validation(format!(
            "Ce modpack cible Minecraft {} et non {}.",
            minecraft.trim(),
            mc_version
        )));
    }
    let loader_version = dependency_string(&index, loader_dependency)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            EclatError::Validation(format!(
                "Ce modpack n'est pas prévu pour {} (dépendance {} absente).",
                loader_label(profile.loader),
                loader_dependency
            ))
        })?;
    let mut warnings = Vec::new();
    if let Some(profile_loader_version) = profile
        .loader_version
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !profile_loader_version.eq_ignore_ascii_case(&loader_version) {
            warnings.push(format!(
                "Le modpack utilise {} {loader_version} alors que ta version est réglée sur {profile_loader_version}. Vérifie le loader avant de lancer le jeu.",
                loader_label(profile.loader)
            ));
        }
    }

    let (planned, skipped_files) = plan_downloads(&index)?;
    let overrides = extract_overrides(&mut zip, &staging.path)?;
    drop(zip);

    let mut final_map: HashMap<String, FinalFile> = HashMap::new();
    for item in &planned {
        final_map.insert(
            item.key.clone(),
            FinalFile {
                path: item.path.clone(),
                key: item.key.clone(),
                sha1: item.sha1.clone(),
                size_bytes: item.size,
                source: "download",
            },
        );
    }
    for item in &overrides {
        final_map.insert(
            item.key.clone(),
            FinalFile {
                path: item.path.clone(),
                key: item.key.clone(),
                sha1: item.sha1.clone(),
                size_bytes: item.size_bytes,
                source: "override",
            },
        );
    }
    let mut final_files: Vec<FinalFile> = final_map.into_values().collect();
    final_files.sort_by(|left, right| left.path.cmp(&right.path));
    if has_path_conflict(final_files.iter().map(|file| file.key.as_str())) {
        return Err(EclatError::Validation(
            "Le modpack contient un conflit entre un fichier et un dossier.".to_string(),
        ));
    }
    let override_files = final_files
        .iter()
        .filter(|file| file.source == "override")
        .count();

    if !planned.is_empty() {
        let tasks: Vec<DownloadTask> = planned
            .iter()
            .map(|item| DownloadTask {
                url: item.url.clone(),
                destination: staging.path.join("files").join(&item.path),
                sha1: Some(item.sha1.clone()),
                size: Some(item.size),
                label: item.path.clone(),
            })
            .collect();
        let downloader = Downloader::new(4)?;
        downloader
            .download_all(
                tasks,
                CancellationToken::new(),
                std::sync::Arc::new(|_progress| {}),
            )
            .await?;
        for item in &planned {
            let path = staging.path.join("files").join(&item.path);
            let actual = sha1_file(&path)?;
            if !actual.eq_ignore_ascii_case(&item.sha1) {
                return Err(EclatError::Validation(format!(
                    "Le fichier {} ne correspond pas à l'empreinte SHA-1 du modpack.",
                    item.path
                )));
            }
            let size = std::fs::metadata(&path)?.len();
            if size != item.size {
                return Err(EclatError::Validation(format!(
                    "La taille de {} ne correspond pas à celle déclarée dans le modpack.",
                    item.path
                )));
            }
        }
    }

    let fallback_name = if index.name.trim().is_empty() {
        project_title(api, project_id)
            .await
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| display_name(&version))
    } else {
        index.name.clone()
    };
    let name = clean_manifest_name(&clean_label(&fallback_name, "Modpack"));
    let api_version_number = clean_label(&version.version_number, "1.0");
    let version_number = clean_label(&index.version_id, &api_version_number);
    let total_size: u64 = final_files
        .iter()
        .fold(0u64, |total, file| total.saturating_add(file.size_bytes));
    let installed = InstalledModpack {
        project_id: version.project_id.clone(),
        version_id: version.id.clone(),
        name,
        version_number,
        filename: archive_file.filename.clone(),
        sha1: archive_sha1.clone(),
        installed_at: chrono::Utc::now().to_rfc3339(),
        game_version: mc_version.to_string(),
        loader: loader.to_string(),
        loader_version: Some(loader_version),
        files: final_files
            .iter()
            .map(|file| InstalledModpackFile {
                path: file.path.clone(),
                sha1: file.sha1.clone(),
                size_bytes: file.size_bytes,
                source: file.source.to_string(),
            })
            .collect(),
        size_bytes: total_size,
    };

    {
        let _guard = crate::lock_manifest();
        let mut manifest = read_modpack_manifest(&instance)?;
        if let Some(existing) = &manifest.modpack {
            if existing.project_id != project_id {
                return Err(EclatError::Validation(format!(
                    "Un autre modpack ({}) est déjà installé dans cette version. Supprime-le avant d'installer celui-ci.",
                    existing.name
                )));
            }
        }
        let previous = manifest.modpack.clone();
        manifest.modpack = Some(installed.clone());
        commit_modpack(&instance, &staging.path, &final_files, previous.as_ref(), &manifest)?;
        if let Some(previous) = &previous {
            let new_keys: HashSet<&str> = final_files.iter().map(|file| file.key.as_str()).collect();
            for old in &previous.files {
                let key = old.path.to_ascii_lowercase();
                if new_keys.contains(key.as_str()) {
                    continue;
                }
                let old_path = relative_join(&instance, &old.path);
                let Ok(metadata) = std::fs::symlink_metadata(&old_path) else {
                    continue;
                };
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    continue;
                }
                let unchanged = sha1_file(&old_path)
                    .map(|hash| hash.eq_ignore_ascii_case(&old.sha1))
                    .unwrap_or(false);
                if unchanged && std::fs::remove_file(&old_path).is_ok() {
                    prune_empty_parents(&instance, &old_path);
                }
            }
        }
    }

    Ok(ModpackInstallReport {
        installed,
        downloaded_files: planned.len(),
        skipped_files,
        override_files,
        warnings,
    })
}

/// Modpack suivi par Éclat pour cette version, ou `None`.
pub fn get_installed_modpack(
    paths: &AppPaths,
    profile_id: &str,
) -> Result<Option<InstalledModpack>, EclatError> {
    let instance = paths.instance_dir(profile_id)?;
    let _guard = crate::lock_manifest();
    let manifest = read_modpack_manifest(&instance)?;
    Ok(manifest.modpack)
}

/// Supprime le modpack suivi : les fichiers ajoutés encore intacts sont
/// retirés, les fichiers modifiés par le joueur sont conservés.
pub fn remove_modpack(
    paths: &AppPaths,
    profile_id: &str,
) -> Result<ModpackRemovalReport, EclatError> {
    let instance = paths.instance_dir(profile_id)?;
    let _guard = crate::lock_manifest();
    let mut manifest = read_modpack_manifest(&instance)?;
    let Some(modpack) = manifest.modpack.take() else {
        return Ok(ModpackRemovalReport {
            removed: false,
            removed_files: 0,
            kept_files: 0,
        });
    };
    let mut removed_files = 0usize;
    let mut kept_files = 0usize;
    for file in &modpack.files {
        let path = relative_join(&instance, &file.path);
        let mut current = instance.clone();
        let mut symlink = false;
        for part in file.path.split('/') {
            current.push(part);
            if std::fs::symlink_metadata(&current)
                .map(|metadata| metadata.file_type().is_symlink())
                .unwrap_or(false)
            {
                symlink = true;
                break;
            }
        }
        if symlink {
            kept_files += 1;
            continue;
        }
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !metadata.is_file() {
            kept_files += 1;
            continue;
        }
        let unchanged = sha1_file(&path)
            .map(|hash| hash.eq_ignore_ascii_case(&file.sha1))
            .unwrap_or(false);
        if unchanged {
            std::fs::remove_file(&path)?;
            prune_empty_parents(&instance, &path);
            removed_files += 1;
        } else {
            kept_files += 1;
        }
    }
    manifest.version = MODPACK_MANIFEST_VERSION;
    write_modpack_manifest(&instance, &manifest)?;
    Ok(ModpackRemovalReport {
        removed: true,
        removed_files,
        kept_files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn profile(loader: LoaderKind) -> Profile {
        Profile {
            id: "profil-test".to_string(),
            name: "Test".to_string(),
            player_name: None,
            description: String::new(),
            mc_version: "26.4".to_string(),
            loader,
            loader_version: None,
            ram_mb: 4096,
            game_dir: "instances/profil-test".to_string(),
            icon: None,
            cover: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            last_played_at: None,
        }
    }

    fn sha1_hex(bytes: &[u8]) -> String {
        let mut hasher = Sha1::new();
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    }

    fn build_mrpack(index: &serde_json::Value, entries: &[(&str, &[u8])]) -> Vec<u8> {
        use zip::write::SimpleFileOptions;
        use zip::{CompressionMethod, ZipWriter};
        let mut writer = ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("modrinth.index.json", options)
            .expect("index entry");
        writer
            .write_all(&serde_json::to_vec(index).expect("index json"))
            .expect("index write");
        for (name, body) in entries {
            writer.start_file(*name, options).expect("entry");
            writer.write_all(body).expect("entry write");
        }
        writer.finish().expect("finish zip").into_inner()
    }

    fn index_with(
        name: &str,
        version_id: &str,
        deps: serde_json::Value,
        files: Vec<serde_json::Value>,
    ) -> serde_json::Value {
        serde_json::json!({
            "formatVersion": 1,
            "game": "minecraft",
            "versionId": version_id,
            "name": name,
            "files": files,
            "dependencies": deps
        })
    }

    fn file_entry(path: &str, url: &str, body: &[u8], env_client: Option<&str>) -> serde_json::Value {
        let mut entry = serde_json::json!({
            "path": path,
            "hashes": { "sha1": sha1_hex(body), "sha512": "" },
            "downloads": [url],
            "fileSize": body.len()
        });
        if let Some(client) = env_client {
            entry["env"] = serde_json::json!({ "client": client, "server": "required" });
        }
        entry
    }

    async fn mount_pack(
        server: &MockServer,
        archive: Vec<u8>,
        version_id: &str,
        loaders: serde_json::Value,
    ) {
        let version = serde_json::json!([{
            "id": version_id,
            "project_id": "pack",
            "name": "Pack Test",
            "version_number": "1.0.0",
            "game_versions": ["26.4"],
            "loaders": loaders,
            "dependencies": [],
            "files": [
                {
                    "url": format!("{}/files/extra.zip", server.uri()),
                    "filename": "cosign-bundle.zip",
                    "primary": false,
                    "size": 4,
                    "hashes": { "sha1": sha1_hex(b"extra") }
                },
                {
                    "url": format!("{}/files/pack.mrpack", server.uri()),
                    "filename": "pack.mrpack",
                    "primary": true,
                    "size": archive.len(),
                    "hashes": { "sha1": sha1_hex(&archive) }
                }
            ]
        }]);
        Mock::given(method("GET"))
            .and(path_regex("^/project/pack/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(version))
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/pack\\.mrpack$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(archive))
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn search_modpacks_uses_modpack_facets_and_refuses_vanilla() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex("^/search$"))
            .and(wiremock::matchers::query_param("index", "downloads"))
            .and(wiremock::matchers::query_param(
                "facets",
                r#"[["project_type:modpack"],["versions:26.4"],["categories:fabric"]]"#,
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "hits": [{
                    "project_id": "1KVo5zza",
                    "slug": "fabulously-optimized",
                    "title": "Fabulously Optimized",
                    "description": "Optimisations",
                    "author": "Robotkoer",
                    "icon_url": "https://cdn.modrinth.com/data/1KVo5zza/icon.png",
                    "downloads": 5000000,
                    "categories": ["fabric", "optimization"],
                    "versions": ["26.4"]
                }],
                "total_hits": 1,
                "offset": 0,
                "limit": 20
            })))
            .expect(1)
            .mount(&server)
            .await;

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let result = search_modpacks(&api, "  ", "26.4", LoaderKind::Fabric, 0, 20)
            .await
            .expect("recherche modpacks");
        assert_eq!(result.total_hits, 1);
        assert_eq!(result.hits[0].title, "Fabulously Optimized");

        let offline = ModrinthClient::with_base_url(
            ModrinthClient::http_client().unwrap(),
            "http://127.0.0.1:1",
        );
        let error = search_modpacks(&offline, "", "26.4", LoaderKind::Vanilla, 0, 20)
            .await
            .expect_err("vanilla refusé");
        assert!(matches!(error, EclatError::Validation(_)));
        assert!(error.to_string().contains("loader"));
    }

    #[tokio::test]
    async fn refuses_to_install_a_modpack_on_vanilla() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api = ModrinthClient::with_base_url(
            ModrinthClient::http_client().unwrap(),
            "http://127.0.0.1:1",
        );
        let error = install_modpack(&api, &paths, &profile(LoaderKind::Vanilla), "pack")
            .await
            .expect_err("vanilla refusé");
        assert!(matches!(error, EclatError::Validation(_)));
    }

    #[tokio::test]
    async fn installs_modpack_with_downloads_overrides_and_manifest() {
        let server = MockServer::start().await;
        let a_body = b"mod-a-jar".to_vec();
        let target_body = b"downloaded-config".to_vec();
        let url_a = format!("{}/files/a.jar", server.uri());
        let url_target = format!("{}/files/config/target.txt", server.uri());
        let index = index_with(
            "Pack Test",
            "v1.2.3",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![
                file_entry("mods/a.jar", &url_a, &a_body, Some("required")),
                file_entry("config/target.txt", &url_target, &target_body, None),
                file_entry(
                    "mods/serveur.jar",
                    &format!("{}/files/serveur.jar", server.uri()),
                    b"serveur",
                    Some("unsupported"),
                ),
            ],
        );
        let archive = build_mrpack(
            &index,
            &[
                ("overrides/config/a.txt", b"base"),
                ("overrides/config/target.txt", b"override lost"),
                ("overrides/config/keep.txt", b"keep"),
                ("client-overrides/config/a.txt", b"client wins"),
                ("client-overrides/config/target.txt", b"override wins"),
                ("server-overrides/server.properties", b"motd=serveur"),
            ],
        );
        mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/a\\.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(a_body.clone()))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/config/target\\.txt$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(target_body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mut fabric = profile(LoaderKind::Fabric);
        fabric.loader_version = Some("0.19.2".to_string());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let report = install_modpack(&api, &paths, &fabric, "pack")
            .await
            .expect("installation modpack");

        assert_eq!(report.installed.name, "Pack Test");
        assert_eq!(report.installed.version_number, "v1.2.3");
        assert_eq!(report.installed.loader, "fabric");
        assert_eq!(report.installed.loader_version.as_deref(), Some("0.19.3"));
        assert_eq!(report.installed.filename, "pack.mrpack");
        assert_eq!(report.downloaded_files, 2);
        assert_eq!(report.skipped_files, 1);
        assert_eq!(report.override_files, 3);
        assert_eq!(report.warnings.len(), 1);
        assert!(report.warnings[0].contains("0.19.2"), "{:?}", report.warnings);
        assert_eq!(report.installed.files.len(), 4);

        let instance = paths.instance_dir("profil-test").unwrap();
        assert_eq!(std::fs::read(instance.join("mods/a.jar")).unwrap(), a_body);
        assert_eq!(
            std::fs::read(instance.join("config/a.txt")).unwrap(),
            b"client wins"
        );
        assert_eq!(
            std::fs::read(instance.join("config/target.txt")).unwrap(),
            b"override wins"
        );
        assert_eq!(
            std::fs::read(instance.join("config/keep.txt")).unwrap(),
            b"keep"
        );
        assert!(!instance.join("mods/serveur.jar").exists());
        assert!(!instance.join("server.properties").exists());
        assert!(instance.join(MODPACK_MANIFEST_FILE).is_file());
        let stored = get_installed_modpack(&paths, "profil-test")
            .expect("manifeste")
            .expect("modpack installé");
        assert_eq!(stored.project_id, "pack");
        assert_eq!(stored.size_bytes, report.installed.size_bytes);
        let target = stored
            .files
            .iter()
            .find(|file| file.path == "config/target.txt")
            .expect("fichier override");
        assert_eq!(target.source, "override");
        let download = stored
            .files
            .iter()
            .find(|file| file.path == "mods/a.jar")
            .expect("fichier téléchargé");
        assert_eq!(download.source, "download");
        assert!(paths.cache_dir().is_dir());
        let staging_left: Vec<_> = std::fs::read_dir(paths.cache_dir())
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert!(staging_left.is_empty(), "dossier de travail non nettoyé");

        // Un second projet différent est refusé tant que le premier est là.
        let other_index = index_with(
            "Autre Pack",
            "v1",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![],
        );
        let other_archive = build_mrpack(&other_index, &[]);
        server.reset().await;
        let mut other_version = serde_json::json!([{
            "id": "pack-other",
            "project_id": "other",
            "name": "Autre",
            "version_number": "1.0",
            "loaders": ["fabric"],
            "dependencies": [],
            "files": [{
                "url": format!("{}/files/other.mrpack", server.uri()),
                "filename": "other.mrpack",
                "primary": true,
                "size": other_archive.len(),
                "hashes": { "sha1": sha1_hex(&other_archive) }
            }]
        }]);
        let _ = &mut other_version;
        Mock::given(method("GET"))
            .and(path_regex("^/project/other/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(other_version))
            .mount(&server)
            .await;
        let error = install_modpack(&api, &paths, &fabric, "other")
            .await
            .expect_err("second modpack refusé");
        assert!(error.to_string().contains("déjà installé"), "{error}");
        assert!(!instance.join("config/a.txt").with_extension("bak").exists());
    }

    #[tokio::test]
    async fn refuses_wrong_game_loader_and_index_format() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let fabric = profile(LoaderKind::Fabric);

        let cases: Vec<(serde_json::Value, &str)> = vec![
            (
                index_with(
                    "Mauvais jeu",
                    "v1",
                    serde_json::json!({ "minecraft": "1.20.1", "fabric-loader": "0.19.3" }),
                    vec![],
                ),
                "cible Minecraft",
            ),
            (
                index_with(
                    "Mauvais loader",
                    "v1",
                    serde_json::json!({ "minecraft": "26.4", "quilt-loader": "0.30.0" }),
                    vec![],
                ),
                "fabric-loader",
            ),
            (
                serde_json::json!({
                    "formatVersion": 2,
                    "game": "minecraft",
                    "versionId": "v1",
                    "name": "Format 2",
                    "files": [],
                    "dependencies": { "minecraft": "26.4", "fabric-loader": "0.19.3" }
                }),
                "format",
            ),
            (
                serde_json::json!({
                    "formatVersion": 1,
                    "game": "java",
                    "versionId": "v1",
                    "name": "Mauvais jeu",
                    "files": [],
                    "dependencies": { "minecraft": "26.4", "fabric-loader": "0.19.3" }
                }),
                "Minecraft",
            ),
        ];

        for (index, expected) in cases {
            let server = MockServer::start().await;
            let archive = build_mrpack(&index, &[]);
            mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;
            let api = ModrinthClient::with_base_url(
                ModrinthClient::http_client().unwrap(),
                server.uri(),
            );
            let error = install_modpack(&api, &paths, &fabric, "pack")
                .await
                .expect_err("index invalide");
            assert!(
                error.to_string().contains(expected),
                "message inattendu : {error} (attendu {expected})"
            );
        }
        let instance = paths.instance_dir("profil-test").unwrap();
        assert!(!instance.join(MODPACK_MANIFEST_FILE).exists());
    }

    async fn attempt_install(
        paths: &AppPaths,
        profile: &Profile,
        index: serde_json::Value,
        entries: &[(&str, &[u8])],
    ) -> Result<ModpackInstallReport, EclatError> {
        let server = MockServer::start().await;
        let archive = build_mrpack(&index, entries);
        mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;
        let api = ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        install_modpack(&api, paths, profile, "pack").await
    }

    #[tokio::test]
    async fn refuses_unsafe_paths_urls_and_symbolic_links() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let fabric = profile(LoaderKind::Fabric);
        let deps = || serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" });
        let body = b"contenu";
        let url = "https://cdn.modrinth.com/data/test.jar";

        let error = attempt_install(
            &paths,
            &fabric,
            index_with(
                "Traversée",
                "v1",
                deps(),
                vec![file_entry("../escape.jar", url, body, None)],
            ),
            &[],
        )
        .await
        .expect_err("chemin interdit");
        assert!(error.to_string().contains("chemin interdit"), "{error}");

        let error = attempt_install(
            &paths,
            &fabric,
            index_with(
                "Point caché",
                "v1",
                deps(),
                vec![file_entry(".eclat-modpacks.json", url, body, None)],
            ),
            &[],
        )
        .await
        .expect_err("fichier caché interdit");
        assert!(error.to_string().contains("chemin interdit"), "{error}");

        let error = attempt_install(
            &paths,
            &fabric,
            index_with(
                "Doublon",
                "v1",
                deps(),
                vec![
                    file_entry("mods/a.jar", url, body, None),
                    file_entry("mods/A.jar", url, body, None),
                ],
            ),
            &[],
        )
        .await
        .expect_err("doublon");
        assert!(error.to_string().contains("même emplacement"), "{error}");

        let error = attempt_install(
            &paths,
            &fabric,
            index_with(
                "Conflit",
                "v1",
                deps(),
                vec![
                    file_entry("config", url, body, None),
                    file_entry("config/a.txt", url, body, None),
                ],
            ),
            &[],
        )
        .await
        .expect_err("conflit fichier/dossier");
        assert!(error.to_string().contains("conflit"), "{error}");

        let error = attempt_install(
            &paths,
            &fabric,
            index_with(
                "URL interdite",
                "v1",
                deps(),
                vec![file_entry("mods/a.jar", "https://evil.example/a.jar", body, None)],
            ),
            &[],
        )
        .await
        .expect_err("URL interdite");
        assert!(error.to_string().contains("autorisée"), "{error}");

        let mut no_sha = file_entry("mods/a.jar", url, body, None);
        no_sha["hashes"]["sha1"] = serde_json::Value::Null;
        let error = attempt_install(
            &paths,
            &fabric,
            index_with("Sans SHA-1", "v1", deps(), vec![no_sha]),
            &[],
        )
        .await
        .expect_err("SHA-1 manquant");
        assert!(error.to_string().contains("SHA-1"), "{error}");

        assert!(enclosed_parts(None).is_err());
        assert!(enclosed_parts(Some(PathBuf::from("../evil.txt"))).is_err());
        assert!(validate_pack_path("../evil.txt").is_err());
        assert!(validate_pack_path("a/../../evil.txt").is_err());

        let error = attempt_install(
            &paths,
            &fabric,
            index_with("Nom réservé", "v1", deps(), vec![]),
            &[("overrides/CON.txt", b"evil")],
        )
        .await
        .expect_err("nom réservé Windows");
        assert!(error.to_string().contains("réservé"), "{error}");
        assert!(!directory.path().join("evil.txt").exists());
        assert!(!paths
            .instance_dir("profil-test")
            .unwrap()
            .join(MODPACK_MANIFEST_FILE)
            .exists());
    }

    #[tokio::test]
    async fn refuses_a_symbolic_link_override() {
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;
        let server = MockServer::start().await;
        let index = index_with(
            "Lien",
            "v1",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![],
        );
        let mut cursor = std::io::Cursor::new(Vec::new());
        let mut writer = ZipWriter::new(&mut cursor);
        writer
            .start_file("modrinth.index.json", SimpleFileOptions::default())
            .unwrap();
        writer
            .write_all(&serde_json::to_vec(&index).unwrap())
            .unwrap();
        writer
            .add_symlink(
                "overrides/link",
                "../target",
                SimpleFileOptions::default(),
            )
            .unwrap();
        writer.finish().unwrap();
        let archive = cursor.into_inner();
        mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = install_modpack(&api, &paths, &profile(LoaderKind::Fabric), "pack")
            .await
            .expect_err("lien symbolique refusé");
        assert!(error.to_string().contains("lien symbolique"), "{error}");
    }

    #[tokio::test]
    async fn refuses_hash_mismatch_and_leaves_no_files() {
        let server = MockServer::start().await;
        let url = format!("{}/files/bad.jar", server.uri());
        let index = index_with(
            "Hash",
            "v1",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![file_entry("mods/bad.jar", &url, b"attendu", None)],
        );
        let archive = build_mrpack(&index, &[]);
        mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/bad\\.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"attentX".to_vec()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = install_modpack(&api, &paths, &profile(LoaderKind::Fabric), "pack")
            .await
            .expect_err("hash incorrect");
        assert!(error.to_string().contains("SHA-1") || error.to_string().contains("corrompu"), "{error}");
        let instance = paths.instance_dir("profil-test").unwrap();
        assert!(!instance.join("mods/bad.jar").exists());
        assert!(!instance.join(MODPACK_MANIFEST_FILE).exists());
    }

    #[tokio::test]
    async fn preflight_refuses_foreign_file_conflict_without_changing_anything() {
        let server = MockServer::start().await;
        let body = b"jar".to_vec();
        let index = index_with(
            "Conflit",
            "v1",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![
                file_entry("a.jar", &format!("{}/files/a.jar", server.uri()), &body, None),
                file_entry(
                    "config/b.txt",
                    &format!("{}/files/b.txt", server.uri()),
                    b"b",
                    None,
                ),
            ],
        );
        let archive = build_mrpack(&index, &[]);
        mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/a\\.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/b\\.txt$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"b".to_vec()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let instance = paths.instance_dir("profil-test").unwrap();
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(instance.join("config"), b"fichier etranger").unwrap();
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = install_modpack(&api, &paths, &profile(LoaderKind::Fabric), "pack")
            .await
            .expect_err("conflit refusé");
        assert!(error.to_string().contains("gêne"), "{error}");
        assert_eq!(
            std::fs::read(instance.join("config")).unwrap(),
            b"fichier etranger"
        );
        assert!(!instance.join("a.jar").exists());
        assert!(!instance.join(MODPACK_MANIFEST_FILE).exists());
    }

    #[tokio::test]
    async fn reinstall_same_modpack_replaces_files_and_keeps_modified_obsolete() {
        let server = MockServer::start().await;
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let fabric = profile(LoaderKind::Fabric);
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());

        // Version 1
        let body_a1 = b"jar-v1".to_vec();
        let body_old = b"old".to_vec();
        let body_mod = b"mod-v1".to_vec();
        let index1 = index_with(
            "Pack Test",
            "v1",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![
                file_entry("mods/a.jar", &format!("{}/files/a1.jar", server.uri()), &body_a1, None),
                file_entry("old.txt", &format!("{}/files/old.txt", server.uri()), &body_old, None),
                file_entry("mod.txt", &format!("{}/files/mod.txt", server.uri()), &body_mod, None),
            ],
        );
        let archive1 = build_mrpack(&index1, &[]);
        mount_pack(&server, archive1, "pack-v1", serde_json::json!(["fabric"])).await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/a1\\.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body_a1.clone()))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/old\\.txt$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body_old.clone()))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/mod\\.txt$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body_mod.clone()))
            .mount(&server)
            .await;
        install_modpack(&api, &paths, &fabric, "pack")
            .await
            .expect("v1");
        let instance = paths.instance_dir("profil-test").unwrap();
        std::fs::write(instance.join("mod.txt"), b"modifie par le joueur").unwrap();

        // Version 2 du même projet : a.jar change, old.txt et mod.txt disparaissent.
        server.reset().await;
        let body_a2 = b"jar-v2".to_vec();
        let index2 = index_with(
            "Pack Test",
            "v2",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![file_entry(
                "mods/a.jar",
                &format!("{}/files/a2.jar", server.uri()),
                &body_a2,
                None,
            )],
        );
        let archive2 = build_mrpack(&index2, &[]);
        mount_pack(&server, archive2, "pack-v2", serde_json::json!(["fabric"])).await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/a2\\.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body_a2.clone()))
            .mount(&server)
            .await;
        let report = install_modpack(&api, &paths, &fabric, "pack")
            .await
            .expect("v2");
        assert_eq!(report.installed.version_id, "pack-v2");
        assert_eq!(report.installed.version_number, "v2");
        assert_eq!(std::fs::read(instance.join("mods/a.jar")).unwrap(), body_a2);
        assert!(!instance.join("old.txt").exists(), "ancien fichier non modifié conservé");
        assert_eq!(
            std::fs::read(instance.join("mod.txt")).unwrap(),
            b"modifie par le joueur",
            "fichier modifié supprimé"
        );
        let stored = get_installed_modpack(&paths, "profil-test")
            .unwrap()
            .unwrap();
        assert_eq!(stored.files.len(), 1);
    }

    #[tokio::test]
    async fn removes_modpack_and_keeps_modified_files() {
        let server = MockServer::start().await;
        let body_a = b"jar".to_vec();
        let body_keep = b"keep".to_vec();
        let body_remove = b"remove".to_vec();
        let body_deep = b"deep".to_vec();
        let index = index_with(
            "Pack Test",
            "v1",
            serde_json::json!({ "minecraft": "26.4", "fabric-loader": "0.19.3" }),
            vec![
                file_entry("mods/a.jar", &format!("{}/files/a.jar", server.uri()), &body_a, None),
                file_entry("config/keep.txt", &format!("{}/files/keep.txt", server.uri()), &body_keep, None),
                file_entry("config/remove.txt", &format!("{}/files/remove.txt", server.uri()), &body_remove, None),
                file_entry("deep/nested/empty.txt", &format!("{}/files/deep.txt", server.uri()), &body_deep, None),
            ],
        );
        let archive = build_mrpack(&index, &[]);
        mount_pack(&server, archive, "pack-v1", serde_json::json!(["fabric"])).await;
        for (path, body) in [
            ("/files/a\\.jar", body_a),
            ("/files/keep\\.txt", body_keep),
            ("/files/remove\\.txt", body_remove),
            ("/files/deep\\.txt", body_deep),
        ] {
            Mock::given(method("GET"))
                .and(path_regex(format!("^{path}$")))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(body))
                .mount(&server)
                .await;
        }
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        install_modpack(&api, &paths, &profile(LoaderKind::Fabric), "pack")
            .await
            .expect("installation");
        let instance = paths.instance_dir("profil-test").unwrap();
        std::fs::write(instance.join("config/keep.txt"), b"edite").unwrap();

        let report = remove_modpack(&paths, "profil-test").expect("suppression");
        assert!(report.removed);
        assert_eq!(report.removed_files, 3);
        assert_eq!(report.kept_files, 1);
        assert!(!instance.join("mods/a.jar").exists());
        assert!(!instance.join("mods").exists(), "dossier vide non élagué");
        assert!(!instance.join("config/remove.txt").exists());
        assert_eq!(std::fs::read(instance.join("config/keep.txt")).unwrap(), b"edite");
        assert!(!instance.join("deep").exists(), "dossier profond vide non élagué");
        assert!(get_installed_modpack(&paths, "profil-test").unwrap().is_none());
        let again = remove_modpack(&paths, "profil-test").expect("seconde suppression");
        assert!(!again.removed);
        assert_eq!(again.removed_files, 0);
    }

    #[test]
    fn refuses_modpack_manifest_traversal() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let instance = paths.instance_dir("profil-test").unwrap();
        std::fs::create_dir_all(&instance).unwrap();
        let secret = directory.path().join("eclat.db");
        std::fs::write(&secret, b"donnees").expect("secret");
        let manifest = ModpackManifest {
            version: 1,
            modpack: Some(InstalledModpack {
                project_id: "pack".to_string(),
                version_id: "v1".to_string(),
                name: "Evil".to_string(),
                version_number: "1".to_string(),
                filename: "pack.mrpack".to_string(),
                sha1: "a".repeat(40),
                installed_at: "2026-01-01T00:00:00Z".to_string(),
                game_version: "26.4".to_string(),
                loader: "fabric".to_string(),
                loader_version: None,
                files: vec![InstalledModpackFile {
                    path: "../../../eclat.db".to_string(),
                    sha1: "a".repeat(40),
                    size_bytes: 1,
                    source: "download".to_string(),
                }],
                size_bytes: 1,
            }),
        };
        std::fs::write(
            manifest_path(&instance),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        assert!(get_installed_modpack(&paths, "profil-test").is_err());
        assert!(remove_modpack(&paths, "profil-test").is_err());
        assert!(secret.is_file());
    }

    #[tokio::test]
    #[ignore = "réseau réel : cargo test -p core-mods -- --ignored"]
    async fn live_search_and_install_modpack_against_modrinth() {
        let api = ModrinthClient::new(ModrinthClient::http_client().expect("client"));
        let mut fabric = profile(LoaderKind::Fabric);
        fabric.mc_version = "1.21.1".to_string();
        let found = search_modpacks(&api, "", "1.21.1", LoaderKind::Fabric, 0, 5)
            .await
            .expect("recherche réelle des modpacks");
        assert!(!found.hits.is_empty(), "aucun modpack réel pour 1.21.1 Fabric");
        assert!(found
            .hits
            .iter()
            .any(|hit| hit.title.contains("Fabulously Optimized")));

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let report = install_modpack(&api, &paths, &fabric, "fabulously-optimized")
            .await
            .expect("installation réelle d'un modpack");
        assert_eq!(report.installed.project_id, "1KVo5zza");
        assert!(!report.installed.files.is_empty());
        let instance = paths.instance_dir(&fabric.id).unwrap();
        assert!(instance.join(MODPACK_MANIFEST_FILE).is_file());
        for file in &report.installed.files {
            assert!(
                instance.join(&file.path).is_file(),
                "fichier absent : {}",
                file.path
            );
        }
        let removal = remove_modpack(&paths, &fabric.id).expect("suppression réelle");
        assert!(removal.removed);
        assert!(removal.removed_files > 0);
    }
}
