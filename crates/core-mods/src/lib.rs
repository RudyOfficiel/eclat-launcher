//! Mods Modrinth : recherche publique, installation vérifiée et suivi local.
//!
//! L'API Modrinth ne demande pas de clé. Chaque fichier est vérifié par SHA-1
//! avant d'être écrit dans le dossier `mods` de l'instance. Le manifeste
//! `.eclat-mods.json` garde la trace de ce qu'Éclat a installé : un fichier
//! inconnu n'est jamais écrasé silencieusement.

use std::collections::{HashSet, VecDeque};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use core_profiles::model::{LoaderKind, Profile};
use downloader::{DownloadTask, Downloader};
use eclat_core::{
    error::EclatError,
    paths::{validate_file_component, AppPaths},
};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

pub const DEFAULT_API_BASE: &str = "https://api.modrinth.com/v2";
pub const MANIFEST_FILE: &str = ".eclat-mods.json";
const MANIFEST_VERSION: u32 = 1;
const MAX_DEPENDENCY_DEPTH: usize = 12;
const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;
const MAX_API_RESPONSE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_MOD_BYTES: u64 = 512 * 1024 * 1024;
static MANIFEST_LOCK: Mutex<()> = Mutex::new(());

fn lock_manifest() -> std::sync::MutexGuard<'static, ()> {
    MANIFEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn validate_modrinth_id(value: &str) -> Result<(), EclatError> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 64
        || !value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(EclatError::Validation(
            "L'identifiant Modrinth est invalide.".to_string(),
        ));
    }
    Ok(())
}

fn is_allowed_icon_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|parsed| {
        parsed.scheme() == "https"
            && matches!(
                parsed.host_str(),
                Some("cdn.modrinth.com") | Some("cdn-raw.modrinth.com")
            )
    })
}

fn validate_mod_download_url(url: &str) -> Result<(), EclatError> {
    let parsed = reqwest::Url::parse(url).map_err(|_| {
        EclatError::Validation("L'adresse du fichier du mod est invalide.".to_string())
    })?;
    if parsed.scheme() == "https"
        && matches!(
            parsed.host_str(),
            Some("cdn.modrinth.com") | Some("cdn-raw.modrinth.com") | Some("api.modrinth.com")
        )
    {
        return Ok(());
    }
    let host = parsed.host_str().unwrap_or_default();
    if matches!(parsed.scheme(), "http" | "https")
        && matches!(host, "127.0.0.1" | "localhost" | "[::1]")
    {
        return Ok(());
    }
    Err(EclatError::Validation(
        "L'adresse du fichier du mod n'est pas sécurisée.".to_string(),
    ))
}

async fn read_json_limited<T: for<'de> Deserialize<'de>>(
    mut response: reqwest::Response,
) -> Result<T, EclatError> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_API_RESPONSE_BYTES)
    {
        return Err(EclatError::Validation(
            "La réponse de Modrinth est trop volumineuse.".to_string(),
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| EclatError::Internal("Réseau Modrinth : réponse interrompue.".to_string()))?
    {
        if bytes.len() as u64 + chunk.len() as u64 > MAX_API_RESPONSE_BYTES {
            return Err(EclatError::Validation(
                "La réponse de Modrinth est trop volumineuse.".to_string(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| EclatError::Internal("Réponse Modrinth illisible.".to_string()))
}

/// Client Modrinth. `base_url` permet de tester contre un serveur simulé.
#[derive(Clone)]
pub struct ModrinthClient {
    client: reqwest::Client,
    base_url: String,
}

impl ModrinthClient {
    pub fn new(client: reqwest::Client) -> Self {
        Self {
            client,
            base_url: DEFAULT_API_BASE.to_string(),
        }
    }

    pub fn with_base_url(client: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }

    pub fn http_client() -> Result<reqwest::Client, EclatError> {
        reqwest::Client::builder()
            .user_agent(downloader::USER_AGENT)
            .connect_timeout(std::time::Duration::from_secs(20))
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|error| EclatError::Internal(format!("Client HTTP invalide : {error}")))
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(&self, url: &str) -> Result<T, EclatError> {
        let response = self
            .client
            .get(url)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(|_| EclatError::Internal("Réseau Modrinth : impossible de joindre le serveur.".to_string()))?;
        let status = response.status();
        if !status.is_success() {
            return Err(EclatError::Internal(format!(
                "Modrinth a répondu {} pour cette demande.",
                status.as_u16()
            )));
        }
        read_json_limited(response).await
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModSearchHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub categories: Vec<String>,
    pub versions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModSearchResult {
    pub hits: Vec<ModSearchHit>,
    pub total_hits: u64,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Debug, Deserialize)]
struct RawSearchResult {
    #[serde(default)]
    hits: Vec<RawHit>,
    #[serde(default)]
    total_hits: u64,
}

#[derive(Debug, Deserialize)]
struct RawHit {
    #[serde(default)]
    project_id: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    icon_url: Option<String>,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    versions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledMod {
    pub project_id: String,
    pub version_id: String,
    /// Numéro de version lisible fourni par Modrinth (absent des anciens manifestes).
    #[serde(default)]
    pub version_number: Option<String>,
    pub name: String,
    pub filename: String,
    pub sha1: String,
    pub installed_at: String,
    pub game_version: String,
    pub loader: String,
    pub dependencies: Vec<String>,
    pub size_bytes: u64,
    /// Faux quand le fichier a disparu du dossier `mods`.
    pub present: bool,
    /// Vrai quand le mod est désactivé : le fichier est renommé en `.disabled`
    /// et le jeu ne le charge plus.
    #[serde(default)]
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub installed: InstalledMod,
    pub dependencies: Vec<InstalledMod>,
    /// Dépendances requises qui n'ont pas pu être résolues, avec la raison.
    pub unresolved: Vec<String>,
}

/// État d'un mod installé par rapport à la dernière version compatible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModUpdateStatus {
    Update,
    Latest,
    Incompatible,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModUpdateInfo {
    pub project_id: String,
    pub name: String,
    pub current_version_id: String,
    pub current_version_number: Option<String>,
    pub latest_version_id: Option<String>,
    pub latest_version_number: Option<String>,
    pub latest_file_name: Option<String>,
    pub status: ModUpdateStatus,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModUpdatesReport {
    pub checked: u32,
    pub updates: Vec<ModUpdateInfo>,
    pub update_count: u32,
    pub incompatible_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ModManifest {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    mods: Vec<InstalledMod>,
}

mod modpacks;
pub use modpacks::{
    get_installed_modpack, install_modpack, remove_modpack, search_modpacks, InstalledModpack,
    InstalledModpackFile, ModpackInstallReport, ModpackRemovalReport, MODPACK_MANIFEST_FILE,
};

/// Type de ressource Modrinth géré en plus des mods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    ResourcePack,
    Shader,
}

impl AssetKind {
    pub fn from_key(value: &str) -> Result<Self, EclatError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "resourcepack" | "resourcepacks" => Ok(Self::ResourcePack),
            "shader" | "shaders" => Ok(Self::Shader),
            _ => Err(EclatError::Validation(
                "Ce type de ressource Modrinth est inconnu.".to_string(),
            )),
        }
    }

    fn project_type(self) -> &'static str {
        match self {
            Self::ResourcePack => "resourcepack",
            Self::Shader => "shader",
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::ResourcePack => "resourcepacks",
            Self::Shader => "shaderpacks",
        }
    }

    fn manifest_file(self) -> &'static str {
        match self {
            Self::ResourcePack => ".eclat-resourcepacks.json",
            Self::Shader => ".eclat-shaders.json",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::ResourcePack => "pack de textures",
            Self::Shader => "shader",
        }
    }

    fn manifest_label(self) -> &'static str {
        match self {
            Self::ResourcePack => "packs de textures",
            Self::Shader => "shaders",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct AssetManifest {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    items: Vec<InstalledMod>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawVersion {
    #[serde(default)]
    id: String,
    #[serde(default)]
    project_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    version_number: String,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    date_published: String,
    #[serde(default)]
    dependencies: Vec<RawDependency>,
    #[serde(default)]
    files: Vec<RawFile>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawDependency {
    #[serde(default)]
    version_id: Option<String>,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    dependency_type: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RawFile {
    #[serde(default)]
    url: String,
    #[serde(default)]
    filename: String,
    #[serde(default)]
    primary: bool,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    hashes: RawHashes,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct RawHashes {
    #[serde(default)]
    sha1: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawProject {
    #[serde(default)]
    title: String,
    #[serde(default)]
    slug: String,
}

fn loader_key(loader: LoaderKind) -> Result<&'static str, EclatError> {
    match loader {
        LoaderKind::Fabric => Ok("fabric"),
        LoaderKind::Quilt => Ok("quilt"),
        LoaderKind::Forge => Ok("forge"),
        LoaderKind::NeoForge => Ok("neoforge"),
        LoaderKind::Vanilla => Err(EclatError::Validation(
            "Un profil Vanilla n'accepte pas de mods. Choisis un profil Fabric, Quilt, Forge ou NeoForge."
                .to_string(),
        )),
    }
}

fn build_facets(mc_version: &str, loader: &str) -> String {
    let facets = vec![
        vec!["project_type:mod".to_string()],
        vec![format!("versions:{mc_version}")],
        vec![format!("categories:{loader}")],
    ];
    serde_json::to_string(&facets).unwrap_or_else(|_| "[]".to_string())
}

async fn search_projects(
    api: &ModrinthClient,
    query: &str,
    facets: String,
    offset: u32,
    limit: u32,
) -> Result<ModSearchResult, EclatError> {
    let limit = limit.clamp(1, 20);
    // Sans texte de recherche, Modrinth classe par nombre de téléchargements :
    // les onglets mettent ainsi en avant les projets les plus populaires.
    let index = if query.trim().is_empty() {
        "downloads"
    } else {
        "relevance"
    };
    let url = format!("{}/search", api.base_url());
    let response = api
        .client
        .get(&url)
        .query(&[
            ("query", query.trim().to_string()),
            ("facets", facets),
            ("limit", limit.to_string()),
            ("offset", offset.to_string()),
            ("index", index.to_string()),
        ])
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|error| EclatError::Internal(format!("Réseau Modrinth : {error}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Modrinth a répondu {} pour la recherche.",
            status.as_u16()
        )));
    }
    let raw: RawSearchResult = read_json_limited(response).await?;
    Ok(ModSearchResult {
        hits: raw
            .hits
            .into_iter()
            .map(|hit| ModSearchHit {
                project_id: hit.project_id,
                slug: hit.slug,
                title: hit.title,
                description: hit.description,
                author: hit.author,
                icon_url: hit.icon_url.filter(|url| is_allowed_icon_url(url)),
                downloads: hit.downloads,
                categories: hit.categories,
                versions: hit.versions,
            })
            .collect(),
        total_hits: raw.total_hits,
        offset,
        limit,
    })
}

/// Recherche des mods compatibles avec une version et un loader.
pub async fn search_mods(
    api: &ModrinthClient,
    query: &str,
    mc_version: &str,
    loader: LoaderKind,
    offset: u32,
    limit: u32,
) -> Result<ModSearchResult, EclatError> {
    let loader = loader_key(loader)?;
    let version = mc_version.trim();
    if version.is_empty() {
        return Err(EclatError::Validation(
            "Choisis une version Minecraft avant de chercher des mods.".to_string(),
        ));
    }
    search_projects(api, query, build_facets(version, loader), offset, limit).await
}

/// Dossier `mods` d'une instance. Il est créé au besoin.
pub fn mods_dir(paths: &AppPaths, profile_id: &str) -> Result<PathBuf, EclatError> {
    let directory = paths.instance_dir(profile_id)?.join("mods");
    std::fs::create_dir_all(&directory)?;
    Ok(directory)
}

fn manifest_path(mods: &Path) -> PathBuf {
    mods.join(MANIFEST_FILE)
}

fn read_manifest(mods: &Path) -> Result<ModManifest, EclatError> {
    let path = manifest_path(mods);
    if !path.is_file() {
        return Ok(ModManifest {
            version: MANIFEST_VERSION,
            mods: Vec::new(),
        });
    }
    if std::fs::metadata(&path)?.len() > MAX_MANIFEST_BYTES {
        return Err(EclatError::Validation(format!(
            "Le fichier {MANIFEST_FILE} est trop volumineux. Répare-le ou supprime-le."
        )));
    }
    let mut content = String::new();
    std::fs::File::open(&path)?.read_to_string(&mut content).map_err(|_| {
        EclatError::Validation(format!(
            "Le fichier {MANIFEST_FILE} est illisible. Répare-le ou supprime-le."
        ))
    })?;
    let mut manifest: ModManifest = serde_json::from_str(&content).map_err(|_| {
        EclatError::Validation(format!(
            "Le fichier {MANIFEST_FILE} est illisible. Répare-le ou supprime-le."
        ))
    })?;
    for entry in &manifest.mods {
        ensure_filename(&entry.filename).map_err(|_| {
            EclatError::Validation(format!(
                "Le fichier {MANIFEST_FILE} contient un nom de fichier interdit."
            ))
        })?;
        if entry.project_id.trim().is_empty()
            || entry.project_id.chars().count() > 128
            || entry.version_id.trim().is_empty()
            || entry.version_id.chars().count() > 128
            || entry.project_id.chars().any(char::is_control)
            || entry.version_id.chars().any(char::is_control)
            || entry.name.chars().count() > 256
            || entry.name.chars().any(char::is_control)
            || entry.sha1.len() != 40
            || !entry.sha1.chars().all(|character| character.is_ascii_hexdigit())
        {
            return Err(EclatError::Validation(format!(
                "Le fichier {MANIFEST_FILE} contient une entrée invalide."
            )));
        }
    }
    manifest.version = MANIFEST_VERSION;
    Ok(manifest)
}

fn write_manifest(mods: &Path, manifest: &ModManifest) -> Result<(), EclatError> {
    let path = manifest_path(mods);
    let temporary = mods.join(format!(".eclat-mods.json.tmp-{}", std::process::id()));
    let backup = mods.join(format!(".eclat-mods.json.bak-{}", std::process::id()));
    let bytes = serde_json::to_vec_pretty(manifest)?;
    std::fs::write(&temporary, bytes)?;
    let _ = std::fs::remove_file(&backup);
    let had_previous = path.exists();
    if had_previous {
        if std::fs::rename(&path, &backup).is_err() {
            let _ = std::fs::remove_file(&temporary);
            return Err(EclatError::Internal(
                "Le manifeste des mods n'a pas pu être enregistré.".to_string(),
            ));
        }
    }
    if std::fs::rename(&temporary, &path).is_err() {
        let _ = std::fs::remove_file(&temporary);
        if had_previous {
            let _ = std::fs::rename(&backup, &path);
        }
        return Err(EclatError::Internal(
            "Le manifeste des mods n'a pas pu être enregistré.".to_string(),
        ));
    }
    if had_previous {
        let _ = std::fs::remove_file(&backup);
    }
    Ok(())
}

fn clean_manifest_name(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|character| !character.is_control())
        .take(256)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "Mod".to_string()
    } else {
        trimmed.to_string()
    }
}

fn clean_version_number(value: &str) -> Option<String> {
    let cleaned: String = value
        .chars()
        .filter(|character| !character.is_control())
        .take(64)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

const DISABLED_SUFFIX: &str = ".disabled";

/// Nom du fichier quand le mod est désactivé. Les loaders ne chargent que les
/// fichiers `.jar` : le renommage suffit à écarter le mod du jeu.
fn disabled_filename(filename: &str) -> String {
    format!("{filename}{DISABLED_SUFFIX}")
}

/// Fichier réel d'un mod suivi et son état désactivé, quel que soit son nom.
fn mod_file_on_disk(mods: &Path, filename: &str) -> Option<(PathBuf, bool)> {
    let enabled = mods.join(filename);
    if enabled.is_file() {
        return Some((enabled, false));
    }
    let disabled = mods.join(disabled_filename(filename));
    if disabled.is_file() {
        return Some((disabled, true));
    }
    None
}

fn mod_is_disabled_on_disk(mods: &Path, entry: &InstalledMod) -> bool {
    !mods.join(&entry.filename).is_file()
        && mods.join(disabled_filename(&entry.filename)).is_file()
}

/// Refuse de supprimer ou remplacer un fichier suivi que le joueur a modifié.
fn ensure_tracked_file_unmodified(
    directory: &Path,
    entry: &InstalledMod,
    action: &str,
) -> Result<(), EclatError> {
    let Some((path, _)) = mod_file_on_disk(directory, &entry.filename) else {
        return Ok(());
    };
    let unchanged = sha1_file(&path)
        .map(|hash| hash.eq_ignore_ascii_case(&entry.sha1))
        .unwrap_or(false);
    if !unchanged {
        return Err(EclatError::Validation(format!(
            "Le fichier {} a été modifié manuellement. Remets-le d'origine ou supprime-le toi-même avant de {}.",
            entry.filename, action
        )));
    }
    Ok(())
}

fn sha1_file(path: &Path) -> Result<String, EclatError> {
    use sha1::{Digest, Sha1};
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn required_sha1(file: &RawFile) -> Result<&str, EclatError> {
    let Some(sha1) = file.hashes.sha1.as_deref().map(str::trim) else {
        return Err(EclatError::Validation(format!(
            "Modrinth ne fournit pas d'empreinte SHA-1 pour {}. Installation refusée par sécurité.",
            file.filename
        )));
    };
    if sha1.len() != 40 || !sha1.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(EclatError::Validation(format!(
            "L'empreinte SHA-1 de {} est invalide. Installation refusée.",
            file.filename
        )));
    }
    Ok(sha1)
}

fn pick_file(version: &RawVersion) -> Result<&RawFile, EclatError> {
    let file = version
        .files
        .iter()
        .find(|file| file.primary)
        .or_else(|| version.files.first())
        .ok_or_else(|| {
            EclatError::Internal(format!(
                "La version {} ne contient aucun fichier téléchargeable.",
                version.name
            ))
        })?;
    if file.url.trim().is_empty() || file.filename.trim().is_empty() {
        return Err(EclatError::Internal(format!(
            "Le fichier de {} est incomplet dans l'API Modrinth.",
            version.name
        )));
    }
    Ok(file)
}

async fn fetch_versions(
    api: &ModrinthClient,
    project: &str,
    loader: &str,
    mc_version: &str,
) -> Result<Vec<RawVersion>, EclatError> {
    validate_modrinth_id(project)?;
    let url = format!("{}/project/{project}/version", api.base_url());
    let loaders = serde_json::to_string(&[loader]).unwrap_or_else(|_| "[]".to_string());
    let games = serde_json::to_string(&[mc_version]).unwrap_or_else(|_| "[]".to_string());
    let response = api
        .client
        .get(&url)
        .query(&[("loaders", loaders), ("game_versions", games)])
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|error| EclatError::Internal(format!("Réseau Modrinth : {error}")))?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(EclatError::NotFound(
            "Ce projet n'existe pas sur Modrinth.".to_string(),
        ));
    }
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Modrinth a répondu {} pour les versions.",
            status.as_u16()
        )));
    }
    let mut versions: Vec<RawVersion> = read_json_limited(response).await?;
    sort_versions_newest_first(&mut versions);
    Ok(versions)
}

/// Trie les versions de la plus récente à la plus ancienne. Les versions sans
/// date de publication gardent l'ordre fourni par l'API.
fn sort_versions_newest_first(versions: &mut [RawVersion]) {
    versions.sort_by(|left, right| {
        let key = |version: &RawVersion| {
            chrono::DateTime::parse_from_rfc3339(&version.date_published)
                .map(|date| date.timestamp_millis())
                .unwrap_or(i64::MIN)
        };
        key(right).cmp(&key(left))
    });
}

async fn fetch_version(api: &ModrinthClient, version_id: &str) -> Result<RawVersion, EclatError> {
    validate_modrinth_id(version_id)?;
    api.get_json::<RawVersion>(&format!("{}/version/{version_id}", api.base_url()))
        .await
}

async fn project_title(api: &ModrinthClient, project: &str) -> Option<String> {
    validate_modrinth_id(project).ok()?;
    let project = api
        .get_json::<RawProject>(&format!("{}/project/{project}", api.base_url()))
        .await
        .ok()?;
    if !project.title.trim().is_empty() {
        Some(project.title)
    } else if !project.slug.trim().is_empty() {
        Some(project.slug)
    } else {
        None
    }
}

async fn download_mod_file(
    destination: &Path,
    file: &RawFile,
    expected_sha1: &str,
    label: &str,
) -> Result<u64, EclatError> {
    validate_mod_download_url(&file.url)?;
    let downloader = Downloader::new(1)?;
    downloader
        .download_all(
            vec![DownloadTask {
                url: file.url.clone(),
                destination: destination.to_path_buf(),
                sha1: Some(expected_sha1.to_string()),
                size: if file.size > 0 { Some(file.size) } else { None },
                label: label.to_string(),
            }],
            CancellationToken::new(),
            std::sync::Arc::new(|_progress| {}),
        )
        .await?;
    let size = std::fs::metadata(destination)
        .map(|metadata| metadata.len())
        .unwrap_or(file.size);
    if size > MAX_MOD_BYTES {
        let _ = std::fs::remove_file(destination);
        return Err(EclatError::Validation(
            "Le fichier du mod dépasse la taille maximale autorisée.".to_string(),
        ));
    }
    Ok(size)
}

fn ensure_filename(filename: &str) -> Result<(), EclatError> {
    validate_file_component(filename)?;
    if filename.starts_with('.') || filename == MANIFEST_FILE {
        return Err(EclatError::Validation(
            "Le fichier du mod porte un nom interdit.".to_string(),
        ));
    }
    Ok(())
}

/// Installe un projet et ses dépendances requises dans l'instance du profil.
pub async fn install_mod(
    api: &ModrinthClient,
    paths: &AppPaths,
    profile: &Profile,
    project_id: &str,
) -> Result<InstallReport, EclatError> {
    let loader = loader_key(profile.loader)?;
    let project_id = project_id.trim();
    validate_modrinth_id(project_id)?;
    let mods = mods_dir(paths, &profile.id)?;
    {
        let _guard = lock_manifest();
        let _ = read_manifest(&mods)?;
    }

    let versions = fetch_versions(api, project_id, loader, &profile.mc_version).await?;
    let root_version = versions.into_iter().next().ok_or_else(|| {
        EclatError::Validation(format!(
            "Aucune version de ce mod n'est publiée pour {} avec {loader}.",
            profile.mc_version
        ))
    })?;
    if !root_version.loaders.is_empty() && !root_version.loaders.iter().any(|item| item == loader) {
        return Err(EclatError::Validation(format!(
            "Ce mod ne déclare pas le loader {loader}."
        )));
    }
    if root_version.files.is_empty() {
        return Err(EclatError::Internal(
            "Ce mod n'a aucun fichier téléchargeable sur Modrinth.".to_string(),
        ));
    }

    let root_title = project_title(api, project_id).await;
    let mut queue: VecDeque<(RawVersion, usize)> = VecDeque::new();
    let mut visited: HashSet<String> = HashSet::new();
    visited.insert(project_id.to_string());
    queue.push_back((root_version, 0));

    let mut installed: Vec<InstalledMod> = Vec::new();
    let mut unresolved: Vec<String> = Vec::new();
    let mut first = true;

    while let Some((version, depth)) = queue.pop_front() {
        validate_modrinth_id(&version.project_id)?;
        validate_modrinth_id(&version.id)?;
        let file = pick_file(&version)?.clone();
        ensure_filename(&file.filename)?;
        let expected_sha1 = required_sha1(&file)?.to_ascii_lowercase();
        validate_mod_download_url(&file.url)?;
        if file.size > MAX_MOD_BYTES {
            return Err(EclatError::Validation(format!(
                "Le fichier {} dépasse la taille maximale autorisée.",
                file.filename
            )));
        }
        let destination = mods.join(&file.filename);

        let title = if first {
            root_title
                .clone()
                .filter(|title| !title.trim().is_empty())
                .unwrap_or_else(|| display_name(&version))
        } else {
            project_title(api, &version.project_id)
                .await
                .unwrap_or_else(|| display_name(&version))
        };
        first = false;

        let dependencies: Vec<String> = version
            .dependencies
            .iter()
            .filter(|dependency| dependency.dependency_type == "required")
            .filter_map(|dependency| dependency.project_id.clone())
            .collect();

        let mut entry = InstalledMod {
            project_id: version.project_id.clone(),
            version_id: version.id.clone(),
            version_number: clean_version_number(&version.version_number),
            name: clean_manifest_name(&title),
            filename: file.filename.clone(),
            sha1: expected_sha1.clone(),
            installed_at: chrono::Utc::now().to_rfc3339(),
            game_version: profile.mc_version.clone(),
            loader: loader.to_string(),
            dependencies: dependencies.clone(),
            size_bytes: 0,
            present: true,
            disabled: false,
        };

        let previous_snapshot = {
            let _guard = lock_manifest();
            let manifest = read_manifest(&mods)?;
            manifest
                .mods
                .into_iter()
                .find(|item| item.project_id == version.project_id)
        };
        if let Some(previous) = &previous_snapshot {
            ensure_tracked_file_unmodified(&mods, previous, "le mettre à jour")?;
        }
        let same_content = destination.is_file()
            && sha1_file(&destination)
                .map(|hash| hash.eq_ignore_ascii_case(&expected_sha1))
                .unwrap_or(false);

        if same_content {
            let _guard = lock_manifest();
            let mut manifest = read_manifest(&mods)?;
            let previous = manifest
                .mods
                .iter()
                .find(|item| item.project_id == version.project_id)
                .cloned();
            entry.size_bytes = std::fs::metadata(&destination)
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            manifest
                .mods
                .retain(|existing| existing.project_id != entry.project_id);
            manifest.mods.push(entry.clone());
            write_manifest(&mods, &manifest)?;
            if let Some(previous) = previous {
                for name in [
                    previous.filename.clone(),
                    disabled_filename(&previous.filename),
                ] {
                    let old_file = mods.join(name);
                    if old_file != destination && old_file.is_file() {
                        // Suppression au mieux : le manifeste est déjà cohérent.
                        let _ = std::fs::remove_file(&old_file);
                    }
                }
            }
        } else {
            let disabled_destination = mods.join(disabled_filename(&file.filename));
            for existing in [&destination, &disabled_destination] {
                if existing.exists() {
                    let known_same_name = previous_snapshot
                        .as_ref()
                        .is_some_and(|item| item.filename == file.filename);
                    if !known_same_name {
                        let existing_name = if existing == &destination {
                            file.filename.clone()
                        } else {
                            disabled_filename(&file.filename)
                        };
                        return Err(EclatError::Validation(format!(
                            "Le fichier {} existe déjà et n'a pas été installé par Éclat. Renomme-le ou supprime-le avant d'installer ce mod.",
                            existing_name
                        )));
                    }
                }
            }
            // Téléchargement dans un fichier temporaire : le fichier actuel du
            // mod reste intact tant que le nouveau n'est pas vérifié.
            let temporary = mods.join(format!(
                ".eclat-download-{}-{}.part",
                std::process::id(),
                file.filename
            ));
            let _ = std::fs::remove_file(&temporary);
            let label = format!("{} ({})", version.project_id, file.filename);
            if let Err(error) = download_mod_file(&temporary, &file, &expected_sha1, &label).await {
                let _ = std::fs::remove_file(&temporary);
                return Err(error);
            }
            let actual = match sha1_file(&temporary) {
                Ok(value) => value,
                Err(error) => {
                    let _ = std::fs::remove_file(&temporary);
                    return Err(error);
                }
            };
            if !actual.eq_ignore_ascii_case(&expected_sha1) {
                let _ = std::fs::remove_file(&temporary);
                return Err(EclatError::Validation(format!(
                    "Le fichier {} ne correspond pas à l'empreinte SHA-1 de Modrinth.",
                    file.filename
                )));
            }

            let _guard = lock_manifest();
            let mut manifest = read_manifest(&mods)?;
            let previous = manifest
                .mods
                .iter()
                .find(|item| item.project_id == version.project_id)
                .cloned();
            // Un mod désactivé reste désactivé après une mise à jour.
            let keep_disabled = previous
                .as_ref()
                .is_some_and(|item| mod_is_disabled_on_disk(&mods, item));
            let final_destination = if keep_disabled {
                disabled_destination.clone()
            } else {
                destination.clone()
            };
            let backup = mods.join(format!(
                ".eclat-old-{}-{}.bak",
                std::process::id(),
                file.filename
            ));
            let _ = std::fs::remove_file(&backup);
            let had_destination = final_destination.exists();
            if had_destination {
                let same = sha1_file(&final_destination)
                    .map(|hash| hash.eq_ignore_ascii_case(&expected_sha1))
                    .unwrap_or(false);
                let known_same_name = previous
                    .as_ref()
                    .is_some_and(|item| item.filename == file.filename);
                if !same && !known_same_name {
                    let _ = std::fs::remove_file(&temporary);
                    return Err(EclatError::Validation(format!(
                        "Le fichier {} existe déjà et n'a pas été installé par Éclat. Renomme-le ou supprime-le avant d'installer ce mod.",
                        file.filename
                    )));
                }
                if std::fs::rename(&final_destination, &backup).is_err() {
                    let _ = std::fs::remove_file(&temporary);
                    return Err(EclatError::Internal(
                        "Le fichier du mod n'a pas pu être remplacé.".to_string(),
                    ));
                }
            }
            entry.disabled = keep_disabled;
            entry.size_bytes = std::fs::metadata(&temporary)
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            if std::fs::rename(&temporary, &final_destination).is_err() {
                let _ = std::fs::remove_file(&temporary);
                if had_destination {
                    let _ = std::fs::rename(&backup, &final_destination);
                }
                return Err(EclatError::Internal(
                    "Le fichier du mod n'a pas pu être installé.".to_string(),
                ));
            }
            manifest
                .mods
                .retain(|existing| existing.project_id != entry.project_id);
            manifest.mods.push(entry.clone());
            if let Err(error) = write_manifest(&mods, &manifest) {
                let _ = std::fs::remove_file(&final_destination);
                if had_destination {
                    let _ = std::fs::rename(&backup, &final_destination);
                }
                return Err(error);
            }
            if had_destination {
                let _ = std::fs::remove_file(&backup);
            }
            if let Some(previous) = previous {
                for name in [
                    previous.filename.clone(),
                    disabled_filename(&previous.filename),
                ] {
                    let old_file = mods.join(name);
                    if old_file != final_destination && old_file.is_file() {
                        let _ = std::fs::remove_file(&old_file);
                    }
                }
            }
        }
        installed.push(entry);

        if depth >= MAX_DEPENDENCY_DEPTH {
            unresolved.push(format!(
                "{} : dépendances trop profondes.",
                version.project_id
            ));
            continue;
        }

        for dependency in &version.dependencies {
            if dependency.dependency_type != "required" {
                continue;
            }
            let Some(project) = dependency.project_id.clone() else {
                unresolved.push(format!(
                    "Une dépendance de {} ne donne pas de projet.",
                    version.project_id
                ));
                continue;
            };
            if !visited.insert(project.clone()) {
                continue;
            }
            let resolved = match dependency.version_id.clone() {
                Some(version_id) => match fetch_version(api, &version_id).await {
                    Ok(version) => {
                        validate_pinned_dependency(&version, &project, loader, &profile.mc_version)
                            .map(|_| version)
                    }
                    Err(error) => Err(error),
                },
                None => match fetch_versions(api, &project, loader, &profile.mc_version).await {
                    Ok(mut versions) => match versions.drain(..).next() {
                        Some(version) => Ok(version),
                        None => Err(EclatError::NotFound(format!(
                            "Aucune version compatible pour la dépendance {project}."
                        ))),
                    },
                    Err(error) => Err(error),
                },
            };
            match resolved {
                Ok(version) => queue.push_back((version, depth + 1)),
                Err(error) => unresolved.push(format!(
                    "{project} : {}",
                    eclat_core::error::friendly_message(&error)
                )),
            }
        }
    }

    let mut root = installed
        .first()
        .cloned()
        .ok_or_else(|| EclatError::Internal("Aucun mod installé.".to_string()))?;
    // Le premier élément peut être une dépendance : retrouve le projet demandé.
    if root.project_id != project_id {
        if let Some(found) = installed
            .iter()
            .find(|entry| entry.project_id == project_id)
        {
            root = found.clone();
        }
    }
    let dependencies = installed
        .into_iter()
        .filter(|entry| entry.project_id != root.project_id)
        .collect();

    Ok(InstallReport {
        installed: root,
        dependencies,
        unresolved,
    })
}

/// Vérifie qu'une dépendance épinglée par identifiant de version correspond
/// bien au projet, à la version Minecraft et au loader du profil.
fn validate_pinned_dependency(
    version: &RawVersion,
    project: &str,
    loader: &str,
    mc_version: &str,
) -> Result<(), EclatError> {
    if !version.project_id.is_empty() && version.project_id != project {
        return Err(EclatError::Validation(format!(
            "La dépendance {project} pointe vers un autre projet sur Modrinth."
        )));
    }
    if !version.game_versions.is_empty()
        && !version.game_versions.iter().any(|item| item == mc_version)
    {
        return Err(EclatError::Validation(format!(
            "La dépendance {project} n'est pas compatible avec Minecraft {mc_version}."
        )));
    }
    if !version.loaders.is_empty() && !version.loaders.iter().any(|item| item == loader) {
        return Err(EclatError::Validation(format!(
            "La dépendance {project} ne prend pas en charge {loader}."
        )));
    }
    Ok(())
}

fn display_name(version: &RawVersion) -> String {
    if !version.name.trim().is_empty() {
        version.name.clone()
    } else if !version.version_number.trim().is_empty() {
        version.version_number.clone()
    } else {
        version.project_id.clone()
    }
}

/// Liste les mods suivis par Éclat et vérifie qu'ils sont toujours présents.
pub fn list_installed_mods(
    paths: &AppPaths,
    profile_id: &str,
) -> Result<Vec<InstalledMod>, EclatError> {
    let mods = mods_dir(paths, profile_id)?;
    let _guard = lock_manifest();
    let manifest = read_manifest(&mods)?;
    let mut entries = manifest.mods;
    for entry in &mut entries {
        match mod_file_on_disk(&mods, &entry.filename) {
            Some((path, disabled)) => {
                entry.present = true;
                entry.disabled = disabled;
                if let Ok(metadata) = std::fs::metadata(&path) {
                    entry.size_bytes = metadata.len();
                }
            }
            None => {
                entry.present = false;
            }
        }
    }
    entries.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(entries)
}

/// Supprime un mod suivi : le fichier puis l'entrée du manifeste.
pub fn remove_mod(
    paths: &AppPaths,
    profile_id: &str,
    project_id: &str,
) -> Result<bool, EclatError> {
    let mods = mods_dir(paths, profile_id)?;
    let _guard = lock_manifest();
    let mut manifest = read_manifest(&mods)?;
    let Some(position) = manifest
        .mods
        .iter()
        .position(|entry| entry.project_id == project_id)
    else {
        return Ok(false);
    };
    ensure_filename(&manifest.mods[position].filename)?;
    ensure_tracked_file_unmodified(&mods, &manifest.mods[position], "le supprimer")?;
    let entry = manifest.mods.remove(position);
    if let Some((path, _)) = mod_file_on_disk(&mods, &entry.filename) {
        std::fs::remove_file(&path)?;
    }
    write_manifest(&mods, &manifest)?;
    Ok(true)
}

/// Désactive ou réactive un mod suivi sans le retirer du dossier `mods`.
/// Désactivé, le fichier est renommé en `<nom>.disabled` : les loaders ne
/// chargent que les fichiers `.jar`. L'état est gardé dans le manifeste.
pub fn set_mod_enabled(
    paths: &AppPaths,
    profile_id: &str,
    project_id: &str,
    enabled: bool,
) -> Result<InstalledMod, EclatError> {
    let mods = mods_dir(paths, profile_id)?;
    let _guard = lock_manifest();
    let mut manifest = read_manifest(&mods)?;
    let Some(position) = manifest
        .mods
        .iter()
        .position(|entry| entry.project_id == project_id)
    else {
        return Err(EclatError::Validation(
            "Ce mod n'est pas installé dans cette version.".to_string(),
        ));
    };
    ensure_filename(&manifest.mods[position].filename)?;
    let filename = manifest.mods[position].filename.clone();
    let disabled_name = disabled_filename(&filename);
    let enabled_path = mods.join(&filename);
    let disabled_path = mods.join(&disabled_name);
    let has_enabled = enabled_path.is_file();
    let has_disabled = disabled_path.is_file();
    if !has_enabled && !has_disabled {
        return Err(EclatError::Validation(format!(
            "Le fichier {filename} est introuvable dans le dossier mods."
        )));
    }
    if has_enabled && has_disabled {
        return Err(EclatError::Validation(format!(
            "Les fichiers {filename} et {disabled_name} existent tous les deux. Supprime le doublon avant de changer l'état du mod."
        )));
    }
    let entry = &mut manifest.mods[position];
    if enabled {
        if has_disabled {
            ensure_tracked_file_unmodified(&mods, entry, "le réactiver")?;
            std::fs::rename(&disabled_path, &enabled_path)?;
        }
        entry.disabled = false;
    } else {
        if has_enabled {
            ensure_tracked_file_unmodified(&mods, entry, "le désactiver")?;
            std::fs::rename(&enabled_path, &disabled_path)?;
        }
        entry.disabled = true;
    }
    entry.present = true;
    let active_path = if entry.disabled {
        &disabled_path
    } else {
        &enabled_path
    };
    if let Ok(metadata) = std::fs::metadata(active_path) {
        entry.size_bytes = metadata.len();
    }
    let result = entry.clone();
    write_manifest(&mods, &manifest)?;
    Ok(result)
}

/// Vérifie, pour chaque mod installé présent, s'il existe une version plus
/// récente compatible avec la version Minecraft et le loader du profil. Une
/// erreur réseau sur un projet n'interrompt pas la vérification des autres.
pub async fn check_mod_updates(
    api: &ModrinthClient,
    paths: &AppPaths,
    profile: &Profile,
) -> Result<ModUpdatesReport, EclatError> {
    let mods = list_installed_mods(paths, &profile.id)?;
    let loader = loader_key(profile.loader).ok();
    let mc_version = profile.mc_version.trim().to_string();
    let mut updates: Vec<ModUpdateInfo> = Vec::new();

    for entry in mods.into_iter().filter(|entry| entry.present) {
        let mut info = ModUpdateInfo {
            project_id: entry.project_id.clone(),
            name: entry.name.clone(),
            current_version_id: entry.version_id.clone(),
            current_version_number: entry.version_number.clone(),
            latest_version_id: None,
            latest_version_number: None,
            latest_file_name: None,
            status: ModUpdateStatus::Incompatible,
            error: None,
        };
        let Some(loader) = loader else {
            updates.push(info);
            continue;
        };
        if entry.game_version.trim() != mc_version || entry.loader.trim() != loader {
            updates.push(info);
            continue;
        }
        match fetch_versions(api, &entry.project_id, loader, &mc_version).await {
            Ok(versions) => {
                if let Some(latest) = versions.first() {
                    if !latest.project_id.is_empty() && latest.project_id != entry.project_id {
                        info.status = ModUpdateStatus::Unavailable;
                        info.error = Some(
                            "La réponse de Modrinth ne correspond pas à ce mod.".to_string(),
                        );
                    } else {
                        info.latest_version_id = Some(latest.id.clone());
                        info.latest_version_number =
                            clean_version_number(&latest.version_number);
                        info.latest_file_name = latest
                            .files
                            .iter()
                            .find(|file| file.primary)
                            .or_else(|| latest.files.first())
                            .map(|file| file.filename.clone())
                            .filter(|name| !name.trim().is_empty());
                        if latest.id == entry.version_id {
                            info.status = ModUpdateStatus::Latest;
                            if info.current_version_number.is_none() {
                                info.current_version_number = info.latest_version_number.clone();
                            }
                        } else {
                            info.status = ModUpdateStatus::Update;
                        }
                    }
                }
            }
            Err(error) => {
                info.status = ModUpdateStatus::Unavailable;
                info.error = Some(eclat_core::error::friendly_message(&error));
            }
        }
        updates.push(info);
    }

    updates.sort_by(|left, right| {
        fn rank(status: ModUpdateStatus) -> u8 {
            match status {
                ModUpdateStatus::Update => 0,
                ModUpdateStatus::Incompatible => 1,
                ModUpdateStatus::Unavailable => 2,
                ModUpdateStatus::Latest => 3,
            }
        }
        rank(left.status)
            .cmp(&rank(right.status))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.project_id.cmp(&right.project_id))
    });
    let update_count = updates
        .iter()
        .filter(|entry| entry.status == ModUpdateStatus::Update)
        .count() as u32;
    let incompatible_count = updates
        .iter()
        .filter(|entry| entry.status == ModUpdateStatus::Incompatible)
        .count() as u32;
    let checked = updates.len() as u32;
    Ok(ModUpdatesReport {
        checked,
        updates,
        update_count,
        incompatible_count,
    })
}

/// Met à jour un mod suivi en installant sa dernière version compatible.
pub async fn update_mod(
    api: &ModrinthClient,
    paths: &AppPaths,
    profile: &Profile,
    project_id: &str,
) -> Result<InstallReport, EclatError> {
    let project_id = project_id.trim();
    validate_modrinth_id(project_id)?;
    let mods = mods_dir(paths, &profile.id)?;
    {
        let _guard = lock_manifest();
        let manifest = read_manifest(&mods)?;
        if !manifest
            .mods
            .iter()
            .any(|entry| entry.project_id == project_id)
        {
            return Err(EclatError::Validation(
                "Ce mod n'est pas installé dans cette version.".to_string(),
            ));
        }
    }
    install_mod(api, paths, profile, project_id).await
}

fn build_asset_facets(kind: AssetKind, mc_version: &str) -> String {
    let facets = vec![
        vec![format!("project_type:{}", kind.project_type())],
        vec![format!("versions:{mc_version}")],
    ];
    serde_json::to_string(&facets).unwrap_or_else(|_| "[]".to_string())
}

/// Recherche des packs de textures ou des shaders compatibles avec une version.
pub async fn search_assets(
    api: &ModrinthClient,
    kind: AssetKind,
    query: &str,
    mc_version: &str,
    offset: u32,
    limit: u32,
) -> Result<ModSearchResult, EclatError> {
    let version = mc_version.trim();
    if version.is_empty() {
        return Err(EclatError::Validation(format!(
            "Choisis une version Minecraft avant de chercher des {}.",
            kind.manifest_label()
        )));
    }
    search_projects(api, query, build_asset_facets(kind, version), offset, limit).await
}

/// Dossier `resourcepacks` ou `shaderpacks` d'une instance. Il est créé au besoin.
pub fn assets_dir(
    paths: &AppPaths,
    profile_id: &str,
    kind: AssetKind,
) -> Result<PathBuf, EclatError> {
    let directory = paths.instance_dir(profile_id)?.join(kind.folder());
    std::fs::create_dir_all(&directory)?;
    Ok(directory)
}

fn asset_manifest_path(directory: &Path, kind: AssetKind) -> PathBuf {
    directory.join(kind.manifest_file())
}

fn ensure_asset_filename(filename: &str, kind: AssetKind) -> Result<(), EclatError> {
    validate_file_component(filename)?;
    if filename.starts_with('.') || filename == kind.manifest_file() {
        return Err(EclatError::Validation(format!(
            "Le fichier du {} porte un nom interdit.",
            kind.label()
        )));
    }
    Ok(())
}

fn read_asset_manifest(directory: &Path, kind: AssetKind) -> Result<AssetManifest, EclatError> {
    let path = asset_manifest_path(directory, kind);
    let file_name = kind.manifest_file();
    if !path.is_file() {
        return Ok(AssetManifest {
            version: MANIFEST_VERSION,
            items: Vec::new(),
        });
    }
    if std::fs::metadata(&path)?.len() > MAX_MANIFEST_BYTES {
        return Err(EclatError::Validation(format!(
            "Le fichier {file_name} est trop volumineux. Répare-le ou supprime-le."
        )));
    }
    let mut content = String::new();
    std::fs::File::open(&path)?.read_to_string(&mut content).map_err(|_| {
        EclatError::Validation(format!(
            "Le fichier {file_name} est illisible. Répare-le ou supprime-le."
        ))
    })?;
    let mut manifest: AssetManifest = serde_json::from_str(&content).map_err(|_| {
        EclatError::Validation(format!(
            "Le fichier {file_name} est illisible. Répare-le ou supprime-le."
        ))
    })?;
    for entry in &manifest.items {
        ensure_asset_filename(&entry.filename, kind).map_err(|_| {
            EclatError::Validation(format!(
                "Le fichier {file_name} contient un nom de fichier interdit."
            ))
        })?;
        if entry.project_id.trim().is_empty()
            || entry.project_id.chars().count() > 128
            || entry.version_id.trim().is_empty()
            || entry.version_id.chars().count() > 128
            || entry.project_id.chars().any(char::is_control)
            || entry.version_id.chars().any(char::is_control)
            || entry.name.chars().count() > 256
            || entry.name.chars().any(char::is_control)
            || entry.sha1.len() != 40
            || !entry.sha1.chars().all(|character| character.is_ascii_hexdigit())
        {
            return Err(EclatError::Validation(format!(
                "Le fichier {file_name} contient une entrée invalide."
            )));
        }
    }
    manifest.version = MANIFEST_VERSION;
    Ok(manifest)
}

fn write_asset_manifest(
    directory: &Path,
    kind: AssetKind,
    manifest: &AssetManifest,
) -> Result<(), EclatError> {
    let path = asset_manifest_path(directory, kind);
    let file_name = kind.manifest_file();
    let temporary = directory.join(format!("{file_name}.tmp-{}", std::process::id()));
    let backup = directory.join(format!("{file_name}.bak-{}", std::process::id()));
    let bytes = serde_json::to_vec_pretty(manifest)?;
    std::fs::write(&temporary, bytes)?;
    let _ = std::fs::remove_file(&backup);
    let had_previous = path.exists();
    let failure = || {
        EclatError::Internal(format!(
            "Le manifeste des {} n'a pas pu être enregistré.",
            kind.manifest_label()
        ))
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

async fn fetch_asset_versions(
    api: &ModrinthClient,
    project: &str,
    mc_version: &str,
) -> Result<Vec<RawVersion>, EclatError> {
    validate_modrinth_id(project)?;
    let url = format!("{}/project/{project}/version", api.base_url());
    let games = serde_json::to_string(&[mc_version]).unwrap_or_else(|_| "[]".to_string());
    let response = api
        .client
        .get(&url)
        .query(&[("game_versions", games)])
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|error| EclatError::Internal(format!("Réseau Modrinth : {error}")))?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(EclatError::NotFound(
            "Ce projet n'existe pas sur Modrinth.".to_string(),
        ));
    }
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Modrinth a répondu {} pour les versions.",
            status.as_u16()
        )));
    }
    let mut versions: Vec<RawVersion> = read_json_limited(response).await?;
    sort_versions_newest_first(&mut versions);
    Ok(versions)
}

/// Installe la dernière version compatible d'un pack de textures ou d'un shader
/// dans l'instance du profil. Ces ressources n'ont pas de dépendances ni de loader.
pub async fn install_asset(
    api: &ModrinthClient,
    paths: &AppPaths,
    profile: &Profile,
    project_id: &str,
    kind: AssetKind,
) -> Result<InstallReport, EclatError> {
    let project_id = project_id.trim();
    validate_modrinth_id(project_id)?;
    let versions = fetch_asset_versions(api, project_id, &profile.mc_version).await?;
    let version = versions.into_iter().next().ok_or_else(|| {
        EclatError::Validation(format!(
            "Aucune version de ce {} n'est compatible avec Minecraft {}.",
            kind.label(),
            profile.mc_version
        ))
    })?;
    validate_modrinth_id(&version.project_id)?;
    validate_modrinth_id(&version.id)?;
    let file = pick_file(&version)?.clone();
    ensure_asset_filename(&file.filename, kind)?;
    let expected_sha1 = required_sha1(&file)?.to_ascii_lowercase();
    validate_mod_download_url(&file.url)?;
    if file.size > MAX_MOD_BYTES {
        return Err(EclatError::Validation(format!(
            "Le fichier {} dépasse la taille maximale autorisée.",
            file.filename
        )));
    }

    let directory = assets_dir(paths, &profile.id, kind)?;
    let destination = directory.join(&file.filename);
    let title = project_title(api, project_id)
        .await
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| display_name(&version));
    let mut entry = InstalledMod {
        project_id: version.project_id.clone(),
        version_id: version.id.clone(),
        version_number: clean_version_number(&version.version_number),
        name: clean_manifest_name(&title),
        filename: file.filename.clone(),
        sha1: expected_sha1.clone(),
        installed_at: chrono::Utc::now().to_rfc3339(),
        game_version: profile.mc_version.clone(),
        loader: if version.loaders.is_empty() {
            kind.project_type().to_string()
        } else {
            version.loaders.join(", ")
        },
        dependencies: Vec::new(),
        size_bytes: 0,
        present: true,
        disabled: false,
    };

    let previous_snapshot = {
        let _guard = lock_manifest();
        let manifest = read_asset_manifest(&directory, kind)?;
        manifest
            .items
            .into_iter()
            .find(|item| item.project_id == version.project_id)
    };
    if let Some(previous) = &previous_snapshot {
        ensure_tracked_file_unmodified(&directory, previous, "le mettre à jour")?;
    }
    let same_content = destination.is_file()
        && sha1_file(&destination)
            .map(|hash| hash.eq_ignore_ascii_case(&expected_sha1))
            .unwrap_or(false);

    if same_content {
        let _guard = lock_manifest();
        let mut manifest = read_asset_manifest(&directory, kind)?;
        let previous = manifest
            .items
            .iter()
            .find(|item| item.project_id == version.project_id)
            .cloned();
        entry.size_bytes = std::fs::metadata(&destination)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        manifest
            .items
            .retain(|existing| existing.project_id != entry.project_id);
        manifest.items.push(entry.clone());
        write_asset_manifest(&directory, kind, &manifest)?;
        if let Some(previous) = previous {
            if previous.filename != file.filename {
                let old_file = directory.join(&previous.filename);
                if old_file.is_file() {
                    // Suppression au mieux : le manifeste est déjà cohérent.
                    let _ = std::fs::remove_file(&old_file);
                }
            }
        }
    } else {
        if destination.exists() {
            let known_same_name = previous_snapshot
                .as_ref()
                .is_some_and(|item| item.filename == file.filename);
            if !known_same_name {
                return Err(EclatError::Validation(format!(
                    "Le fichier {} existe déjà et n'a pas été installé par Éclat. Renomme-le ou supprime-le avant d'installer ce {}.",
                    file.filename,
                    kind.label()
                )));
            }
        }
        let temporary = directory.join(format!(
            ".eclat-download-{}-{}.part",
            std::process::id(),
            file.filename
        ));
        let _ = std::fs::remove_file(&temporary);
        let label = format!("{} ({})", version.project_id, file.filename);
        if let Err(error) = download_mod_file(&temporary, &file, &expected_sha1, &label).await {
            let _ = std::fs::remove_file(&temporary);
            return Err(error);
        }
        let actual = match sha1_file(&temporary) {
            Ok(value) => value,
            Err(error) => {
                let _ = std::fs::remove_file(&temporary);
                return Err(error);
            }
        };
        if !actual.eq_ignore_ascii_case(&expected_sha1) {
            let _ = std::fs::remove_file(&temporary);
            return Err(EclatError::Validation(format!(
                "Le fichier {} ne correspond pas à l'empreinte SHA-1 de Modrinth.",
                file.filename
            )));
        }

        let _guard = lock_manifest();
        let mut manifest = read_asset_manifest(&directory, kind)?;
        let previous = manifest
            .items
            .iter()
            .find(|item| item.project_id == version.project_id)
            .cloned();
        let backup = directory.join(format!(
            ".eclat-old-{}-{}.bak",
            std::process::id(),
            file.filename
        ));
        let _ = std::fs::remove_file(&backup);
        let had_destination = destination.exists();
        if had_destination {
            let same = sha1_file(&destination)
                .map(|hash| hash.eq_ignore_ascii_case(&expected_sha1))
                .unwrap_or(false);
            let known_same_name = previous
                .as_ref()
                .is_some_and(|item| item.filename == file.filename);
            if !same && !known_same_name {
                let _ = std::fs::remove_file(&temporary);
                return Err(EclatError::Validation(format!(
                    "Le fichier {} existe déjà et n'a pas été installé par Éclat. Renomme-le ou supprime-le avant d'installer ce {}.",
                    file.filename,
                    kind.label()
                )));
            }
            if std::fs::rename(&destination, &backup).is_err() {
                let _ = std::fs::remove_file(&temporary);
                return Err(EclatError::Internal(format!(
                    "Le fichier du {} n'a pas pu être remplacé.",
                    kind.label()
                )));
            }
        }
        entry.size_bytes = std::fs::metadata(&temporary)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if std::fs::rename(&temporary, &destination).is_err() {
            let _ = std::fs::remove_file(&temporary);
            if had_destination {
                let _ = std::fs::rename(&backup, &destination);
            }
            return Err(EclatError::Internal(format!(
                "Le fichier du {} n'a pas pu être installé.",
                kind.label()
            )));
        }
        manifest
            .items
            .retain(|existing| existing.project_id != entry.project_id);
        manifest.items.push(entry.clone());
        if let Err(error) = write_asset_manifest(&directory, kind, &manifest) {
            let _ = std::fs::remove_file(&destination);
            if had_destination {
                let _ = std::fs::rename(&backup, &destination);
            }
            return Err(error);
        }
        if had_destination {
            let _ = std::fs::remove_file(&backup);
        }
        if let Some(previous) = previous {
            if previous.filename != file.filename {
                let old_file = directory.join(&previous.filename);
                if old_file.is_file() {
                    let _ = std::fs::remove_file(&old_file);
                }
            }
        }
    }

    Ok(InstallReport {
        installed: entry,
        dependencies: Vec::new(),
        unresolved: Vec::new(),
    })
}

/// Liste les packs de textures ou shaders suivis par Éclat et vérifie leur présence.
pub fn list_installed_assets(
    paths: &AppPaths,
    profile_id: &str,
    kind: AssetKind,
) -> Result<Vec<InstalledMod>, EclatError> {
    let directory = assets_dir(paths, profile_id, kind)?;
    let _guard = lock_manifest();
    let manifest = read_asset_manifest(&directory, kind)?;
    let mut entries = manifest.items;
    for entry in &mut entries {
        let path = directory.join(&entry.filename);
        entry.present = path.is_file();
        if entry.present {
            if let Ok(metadata) = std::fs::metadata(&path) {
                entry.size_bytes = metadata.len();
            }
        }
    }
    entries.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(entries)
}

/// Supprime un pack de textures ou un shader suivi : le fichier puis l'entrée du manifeste.
pub fn remove_asset(
    paths: &AppPaths,
    profile_id: &str,
    project_id: &str,
    kind: AssetKind,
) -> Result<bool, EclatError> {
    let directory = assets_dir(paths, profile_id, kind)?;
    let _guard = lock_manifest();
    let mut manifest = read_asset_manifest(&directory, kind)?;
    let Some(position) = manifest
        .items
        .iter()
        .position(|entry| entry.project_id == project_id)
    else {
        return Ok(false);
    };
    ensure_asset_filename(&manifest.items[position].filename, kind)?;
    ensure_tracked_file_unmodified(&directory, &manifest.items[position], "le supprimer")?;
    let entry = manifest.items.remove(position);
    let path = directory.join(&entry.filename);
    if path.is_file() {
        std::fs::remove_file(&path)?;
    }
    write_asset_manifest(&directory, kind, &manifest)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path_regex, query_param};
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

    fn version_json(
        project: &str,
        id: &str,
        filename: &str,
        body: &[u8],
        base: &str,
    ) -> serde_json::Value {
        use sha1::{Digest, Sha1};
        let mut hasher = Sha1::new();
        hasher.update(body);
        let sha1 = hex::encode(hasher.finalize());
        serde_json::json!([{
            "id": id,
            "project_id": project,
            "name": format!("{project} 1.0"),
            "version_number": "1.0",
            "game_versions": ["26.4"],
            "loaders": ["fabric"],
            "dependencies": [],
            "files": [{
                "url": format!("{base}/files/{filename}"),
                "filename": filename,
                "primary": true,
                "size": body.len(),
                "hashes": { "sha1": sha1, "sha512": "" }
            }]
        }])
    }

    #[test]
    fn maps_loader_to_modrinth_name() {
        assert_eq!(loader_key(LoaderKind::Fabric).unwrap(), "fabric");
        assert_eq!(loader_key(LoaderKind::Quilt).unwrap(), "quilt");
        assert_eq!(loader_key(LoaderKind::Forge).unwrap(), "forge");
        assert_eq!(loader_key(LoaderKind::NeoForge).unwrap(), "neoforge");
        assert!(loader_key(LoaderKind::Vanilla).is_err());
    }

    #[test]
    fn facets_carry_project_type_version_and_loader() {
        let facets = build_facets("26.4", "fabric");
        assert_eq!(
            facets,
            r#"[["project_type:mod"],["versions:26.4"],["categories:fabric"]]"#
        );
    }

    #[tokio::test]
    async fn search_returns_real_fields() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex("^/search$"))
            .and(query_param("index", "relevance"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "hits": [{
                    "project_id": "AANobbMI",
                    "slug": "sodium",
                    "title": "Sodium",
                    "description": "Rendu moderne",
                    "author": "CaffeineMC",
                    "icon_url": "https://cdn.modrinth.com/sodium.png",
                    "downloads": 123456,
                    "categories": ["optimization"],
                    "versions": ["26.4"]
                }],
                "total_hits": 1,
                "offset": 0,
                "limit": 20
            })))
            .mount(&server)
            .await;

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let result = search_mods(&api, "sodium", "26.4", LoaderKind::Fabric, 0, 20)
            .await
            .expect("search");
        assert_eq!(result.total_hits, 1);
        assert_eq!(result.hits[0].title, "Sodium");
        assert_eq!(result.hits[0].downloads, 123456);
        assert_eq!(result.hits[0].versions, vec!["26.4".to_string()]);
    }

    #[tokio::test]
    async fn empty_query_lists_most_downloaded_mods() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex("^/search$"))
            .and(query_param("index", "downloads"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "hits": [{
                    "project_id": "P7dR8mSH",
                    "slug": "fabric-api",
                    "title": "Fabric API",
                    "description": "API de Fabric",
                    "author": "FabricMC",
                    "icon_url": "https://cdn.modrinth.com/data/P7dR8mSH/icon.png",
                    "downloads": 301627032,
                    "categories": ["library"],
                    "versions": ["26.4"]
                }],
                "total_hits": 4750,
                "offset": 0,
                "limit": 20
            })))
            .expect(1)
            .mount(&server)
            .await;

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let result = search_mods(&api, "   ", "26.4", LoaderKind::Fabric, 0, 20)
            .await
            .expect("featured");
        assert_eq!(result.total_hits, 4750);
        assert_eq!(result.hits[0].title, "Fabric API");
        assert_eq!(result.hits[0].downloads, 301627032);
    }

    #[tokio::test]
    async fn refuses_a_vanilla_profile() {
        let api = ModrinthClient::with_base_url(
            ModrinthClient::http_client().unwrap(),
            "http://127.0.0.1:1",
        );
        let paths = AppPaths::with_root(std::env::temp_dir().join("eclat-mods-vanilla"));
        let error = install_mod(&api, &paths, &profile(LoaderKind::Vanilla), "sodium")
            .await
            .expect_err("vanilla must fail");
        assert!(matches!(error, EclatError::Validation(_)));
    }

    #[tokio::test]
    async fn installs_required_dependencies() {
        let server = MockServer::start().await;
        let root_body = b"root-mod-jar".to_vec();
        let dep_body = b"dependency-jar".to_vec();

        Mock::given(method("GET"))
            .and(path_regex("^/project/sodium/version$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                    "id": "root-version",
                    "project_id": "sodium",
                    "name": "Sodium 1.0",
                    "version_number": "1.0",
                    "game_versions": ["26.4"],
                    "loaders": ["fabric"],
                    "dependencies": [{
                        "version_id": "dep-version",
                        "project_id": "dep",
                        "dependency_type": "required"
                    }],
                    "files": [{
                        "url": format!("{}/files/sodium.jar", server.uri()),
                        "filename": "sodium.jar",
                        "primary": true,
                        "size": root_body.len(),
                        "hashes": { "sha1": sha1_of(&root_body) }
                    }]
                }])),
            )
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex("^/project/sodium$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Sodium"})),
            )
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex("^/version/dep-version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": "dep-version",
                "project_id": "dep",
                "name": "Dependency 1.0",
                "version_number": "1.0",
                "game_versions": ["26.4"],
                "loaders": ["fabric"],
                "dependencies": [],
                "files": [{
                    "url": format!("{}/files/dep.jar", server.uri()),
                    "filename": "dep.jar",
                    "primary": true,
                    "size": dep_body.len(),
                    "hashes": { "sha1": sha1_of(&dep_body) }
                }]
            })))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex("^/project/dep$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Dep"})),
            )
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex("^/files/sodium.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(root_body.clone()))
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex("^/files/dep.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(dep_body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());

        let report = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "sodium")
            .await
            .expect("install");

        assert_eq!(report.installed.project_id, "sodium");
        assert_eq!(report.installed.name, "Sodium");
        assert_eq!(report.dependencies.len(), 1);
        assert_eq!(report.dependencies[0].project_id, "dep");
        assert!(report.unresolved.is_empty());

        let mods = mods_dir(&paths, "profil-test").expect("mods dir");
        assert_eq!(
            std::fs::read(mods.join("sodium.jar")).expect("jar"),
            root_body
        );
        assert!(mods.join("dep.jar").is_file());

        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|entry| entry.present));
    }

    #[tokio::test]
    async fn rejects_a_file_whose_hash_does_not_match() {
        let server = MockServer::start().await;
        let body = b"expected-body".to_vec();
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(version_json(
                "mod",
                "mod-version",
                "mod.jar",
                &body,
                &server.uri(),
            )))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Mod"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/mod.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"corrupt".to_vec()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let result = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod").await;
        assert!(result.is_err());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        assert!(!mods.join("mod.jar").exists());
    }

    #[tokio::test]
    async fn refuses_to_overwrite_an_unknown_file() {
        let server = MockServer::start().await;
        let body = b"new-body".to_vec();
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(version_json(
                "mod",
                "mod-version",
                "mod.jar",
                &body,
                &server.uri(),
            )))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"someone-else").expect("write");

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod")
            .await
            .expect_err("must refuse");
        assert!(
            error.to_string().contains("existe déjà"),
            "message inattendu : {error}"
        );
        assert_eq!(
            std::fs::read(mods.join("mod.jar")).expect("read"),
            b"someone-else"
        );
    }

    #[test]
    fn detects_missing_files_and_removes_mods() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"jar").expect("write");
        let manifest = ModManifest {
            version: MANIFEST_VERSION,
            mods: vec![InstalledMod {
                project_id: "mod".to_string(),
                version_id: "v1".to_string(),
                version_number: Some("1.0".to_string()),
                name: "Mod".to_string(),
                filename: "mod.jar".to_string(),
                sha1: sha1_of(b"jar"),
                installed_at: "2026-01-01T00:00:00Z".to_string(),
                game_version: "26.4".to_string(),
                loader: "fabric".to_string(),
                dependencies: Vec::new(),
                size_bytes: 3,
                present: true,
                disabled: false,
            }],
        };
        write_manifest(&mods, &manifest).expect("write manifest");

        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert!(listed[0].present);

        std::fs::remove_file(mods.join("mod.jar")).expect("remove");
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert!(!listed[0].present);

        std::fs::write(mods.join("mod.jar"), b"jar").expect("write");
        assert!(remove_mod(&paths, "profil-test", "mod").expect("remove mod"));
        assert!(list_installed_mods(&paths, "profil-test")
            .expect("list")
            .is_empty());
        assert!(!mods.join("mod.jar").exists());
        assert!(!remove_mod(&paths, "profil-test", "mod").expect("remove again"));
    }

    #[test]
    fn disables_and_reactivates_a_mod_without_removing_the_file() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"jar").expect("write");
        let stored = stored_mod("mod", "v1", Some("1.0"), "Mod", "mod.jar", "fabric", "26.4");
        write_manifest(
            &mods,
            &ModManifest {
                version: MANIFEST_VERSION,
                mods: vec![stored],
            },
        )
        .expect("manifest");

        let disabled = set_mod_enabled(&paths, "profil-test", "mod", false).expect("disable");
        assert!(disabled.disabled);
        assert!(disabled.present);
        assert!(!mods.join("mod.jar").exists());
        assert!(mods.join("mod.jar.disabled").is_file());
        assert_eq!(std::fs::read(mods.join("mod.jar.disabled")).expect("read"), b"jar");
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert!(listed[0].disabled);
        assert!(listed[0].present);

        // Désactiver un mod déjà désactivé reste sans effet.
        let again = set_mod_enabled(&paths, "profil-test", "mod", false).expect("disable again");
        assert!(again.disabled);
        assert!(mods.join("mod.jar.disabled").is_file());

        let enabled = set_mod_enabled(&paths, "profil-test", "mod", true).expect("enable");
        assert!(!enabled.disabled);
        assert!(mods.join("mod.jar").is_file());
        assert!(!mods.join("mod.jar.disabled").exists());
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert!(!listed[0].disabled);

        // Un fichier modifié manuellement n'est pas renommé.
        std::fs::write(mods.join("mod.jar"), b"edited").expect("edit");
        let error = set_mod_enabled(&paths, "profil-test", "mod", false).expect_err("refuse");
        assert!(error.to_string().contains("modifié manuellement"), "{error}");
        assert!(mods.join("mod.jar").is_file());

        // Un mod désactivé peut être supprimé.
        std::fs::write(mods.join("mod.jar"), b"jar").expect("restore");
        assert!(set_mod_enabled(&paths, "profil-test", "mod", false)
            .expect("disable")
            .disabled);
        assert!(remove_mod(&paths, "profil-test", "mod").expect("remove"));
        assert!(!mods.join("mod.jar.disabled").exists());
        assert!(set_mod_enabled(&paths, "profil-test", "mod", true).is_err());
    }

    #[tokio::test]
    async fn updating_a_disabled_mod_keeps_it_disabled() {
        let server = MockServer::start().await;
        let body = b"new-jar".to_vec();
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(version_json(
                "mod",
                "v2",
                "mod.jar",
                &body,
                &server.uri(),
            )))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Mod"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/mod.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"jar").expect("write");
        let stored = stored_mod("mod", "v1", Some("1.0"), "Mod", "mod.jar", "fabric", "26.4");
        write_manifest(
            &mods,
            &ModManifest {
                version: MANIFEST_VERSION,
                mods: vec![stored],
            },
        )
        .expect("manifest");
        assert!(set_mod_enabled(&paths, "profil-test", "mod", false)
            .expect("disable")
            .disabled);

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let report = update_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod")
            .await
            .expect("update");
        assert_eq!(report.installed.version_id, "v2");
        assert!(report.installed.disabled);
        assert!(!mods.join("mod.jar").exists());
        assert_eq!(std::fs::read(mods.join("mod.jar.disabled")).expect("read"), body);
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert_eq!(listed.len(), 1);
        assert!(listed[0].disabled);
        assert!(listed[0].present);
        assert_eq!(listed[0].version_id, "v2");
    }

    #[tokio::test]
    async fn update_removes_the_previous_file() {
        let server = MockServer::start().await;
        let body = b"new-jar".to_vec();
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(version_json(
                "mod",
                "v2",
                "mod-2.jar",
                &body,
                &server.uri(),
            )))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Mod"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/mod-2.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"old-jar").expect("old file");
        write_manifest(
            &mods,
            &ModManifest {
                version: MANIFEST_VERSION,
                mods: vec![InstalledMod {
                    project_id: "mod".to_string(),
                    version_id: "v1".to_string(),
                    version_number: Some("1.0".to_string()),
                    name: "Mod".to_string(),
                    filename: "mod.jar".to_string(),
                    sha1: sha1_of(b"old-jar"),
                    installed_at: "2026-01-01T00:00:00Z".to_string(),
                    game_version: "26.4".to_string(),
                    loader: "fabric".to_string(),
                    dependencies: Vec::new(),
                    size_bytes: 7,
                    present: true,
                    disabled: false,
                }],
            },
        )
        .expect("manifest");

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let report = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod")
            .await
            .expect("update");
        assert_eq!(report.installed.version_id, "v2");
        assert!(!mods.join("mod.jar").exists(), "ancien fichier conservé");
        assert!(mods.join("mod-2.jar").is_file());
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].filename, "mod-2.jar");
    }

    #[tokio::test]
    #[ignore = "réseau réel : cargo test -p core-mods -- --ignored"]
    async fn live_search_and_install_assets_against_modrinth() {
        let api = ModrinthClient::new(ModrinthClient::http_client().expect("client"));
        let mut vanilla = profile(LoaderKind::Vanilla);
        vanilla.mc_version = "1.21.1".to_string();

        let packs = search_assets(&api, AssetKind::ResourcePack, "", "1.21.1", 0, 5)
            .await
            .expect("recherche réelle des packs de textures");
        assert!(!packs.hits.is_empty(), "aucun pack de textures réel pour 1.21.1");
        let shaders = search_assets(&api, AssetKind::Shader, "", "1.21.1", 0, 5)
            .await
            .expect("recherche réelle des shaders");
        assert!(!shaders.hits.is_empty(), "aucun shader réel pour 1.21.1");

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let pack = install_asset(
            &api,
            &paths,
            &vanilla,
            "fresh-animations",
            AssetKind::ResourcePack,
        )
        .await
        .expect("installation réelle d'un pack de textures");
        assert!(pack.installed.present);
        let packs_dir = assets_dir(&paths, &vanilla.id, AssetKind::ResourcePack).unwrap();
        assert!(packs_dir.join(&pack.installed.filename).is_file());

        let shader = install_asset(
            &api,
            &paths,
            &vanilla,
            "complementary-reimagined",
            AssetKind::Shader,
        )
        .await
        .expect("installation réelle d'un shader");
        assert!(shader.installed.present);
        let shaders_dir = assets_dir(&paths, &vanilla.id, AssetKind::Shader).unwrap();
        assert!(shaders_dir.join(&shader.installed.filename).is_file());
    }

    #[tokio::test]
    #[ignore = "réseau réel : cargo test -p core-mods -- --ignored"]
    async fn live_search_and_install_against_modrinth() {
        let api = ModrinthClient::new(ModrinthClient::http_client().expect("client"));
        let found = search_mods(&api, "sodium", "26.4", LoaderKind::Fabric, 0, 5)
            .await
            .expect("recherche réelle");
        assert!(!found.hits.is_empty(), "aucun mod réel pour 26.4 Fabric");
        assert!(found.hits.iter().any(|hit| hit.title == "Sodium"));

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let report = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "sodium")
            .await
            .expect("installation réelle");
        assert_eq!(report.installed.project_id, "AANobbMI");
        assert!(report.installed.present);
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        assert!(mods.join(&report.installed.filename).is_file());
    }

    fn sha1_of(bytes: &[u8]) -> String {
        use sha1::{Digest, Sha1};
        let mut hasher = Sha1::new();
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    }

    #[test]
    fn refuses_a_manifest_with_a_traversal_filename() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let secret = directory.path().join("eclat.db");
        std::fs::write(&secret, b"donnees").expect("secret");
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        let manifest = ModManifest {
            version: 1,
            mods: vec![InstalledMod {
                project_id: "evil".to_string(),
                version_id: "v1".to_string(),
                version_number: None,
                name: "Evil".to_string(),
                filename: "../../../eclat.db".to_string(),
                sha1: "a".repeat(40),
                installed_at: "2026-01-01T00:00:00Z".to_string(),
                game_version: "26.4".to_string(),
                loader: "fabric".to_string(),
                dependencies: Vec::new(),
                size_bytes: 1,
                present: true,
                disabled: false,
            }],
        };
        std::fs::write(
            manifest_path(&mods),
            serde_json::to_vec(&manifest).expect("json"),
        )
        .expect("manifest");

        assert!(list_installed_mods(&paths, "profil-test").is_err());
        assert!(remove_mod(&paths, "profil-test", "evil").is_err());
        assert!(secret.is_file(), "le fichier hors du dossier mods a été supprimé");
    }

    #[tokio::test]
    async fn refuses_a_file_without_sha1() {
        let server = MockServer::start().await;
        let body = b"mod-body".to_vec();
        let mut payload = version_json(
            "mod",
            "mod-version",
            "mod.jar",
            &body,
            &server.uri(),
        );
        payload[0]["files"][0]["hashes"]["sha1"] = serde_json::Value::Null;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Mod"})),
            )
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod")
            .await
            .expect_err("sha1 required");
        assert!(error.to_string().contains("SHA-1"), "{error}");
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        assert!(!mods.join("mod.jar").exists());
    }

    #[test]
    fn rejects_unsafe_modrinth_ids_and_download_urls() {
        assert!(validate_modrinth_id("sodium").is_ok());
        assert!(validate_modrinth_id("../evil").is_err());
        assert!(validate_modrinth_id("a?x=1").is_err());
        assert!(validate_mod_download_url("https://cdn.modrinth.com/data/x.jar").is_ok());
        assert!(validate_mod_download_url("http://example.com/x.jar").is_err());
        assert!(validate_mod_download_url("file:///C:/x.jar").is_err());
        assert!(!is_allowed_icon_url("http://cdn.modrinth.com/icon.png"));
        assert!(is_allowed_icon_url("https://cdn.modrinth.com/icon.png"));
    }

    #[test]
    fn parses_asset_kinds_and_builds_facets_without_loader() {
        assert_eq!(AssetKind::from_key("resourcepack").unwrap(), AssetKind::ResourcePack);
        assert_eq!(AssetKind::from_key("shader").unwrap(), AssetKind::Shader);
        assert!(AssetKind::from_key("mod").is_err());
        assert_eq!(
            build_asset_facets(AssetKind::ResourcePack, "26.4"),
            r#"[["project_type:resourcepack"],["versions:26.4"]]"#
        );
        assert_eq!(
            build_asset_facets(AssetKind::Shader, "26.4"),
            r#"[["project_type:shader"],["versions:26.4"]]"#
        );
    }

    #[tokio::test]
    async fn asset_search_lists_most_downloaded_without_loader_filter() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex("^/search$"))
            .and(query_param("index", "downloads"))
            .and(query_param(
                "facets",
                r#"[["project_type:resourcepack"],["versions:26.4"]]"#,
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "hits": [{
                    "project_id": "50dA9Sha",
                    "slug": "fresh-animations",
                    "title": "Fresh Animations",
                    "description": "Animations fidèles",
                    "author": "FreshLX",
                    "icon_url": "https://cdn.modrinth.com/data/50dA9Sha/icon.png",
                    "downloads": 123456,
                    "categories": ["tweaks"],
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
        let result = search_assets(&api, AssetKind::ResourcePack, "  ", "26.4", 0, 20)
            .await
            .expect("recherche pack de textures");
        assert_eq!(result.total_hits, 1);
        assert_eq!(result.hits[0].title, "Fresh Animations");
    }

    #[tokio::test]
    async fn installs_lists_and_removes_resource_pack_on_vanilla() {
        let server = MockServer::start().await;
        let body = b"resource-pack-zip".to_vec();
        let mut payload = version_json(
            "fresh",
            "fresh-v1",
            "FreshAnimations.zip",
            &body,
            &server.uri(),
        );
        payload[0]["loaders"] = serde_json::json!(["minecraft"]);
        Mock::given(method("GET"))
            .and(path_regex("^/project/fresh/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/fresh$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "title": "Fresh Animations"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/FreshAnimations.zip$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let report = install_asset(
            &api,
            &paths,
            &profile(LoaderKind::Vanilla),
            "fresh",
            AssetKind::ResourcePack,
        )
        .await
        .expect("installation pack de textures");
        assert_eq!(report.installed.name, "Fresh Animations");
        assert_eq!(report.installed.filename, "FreshAnimations.zip");
        assert!(report.dependencies.is_empty());
        let folder = paths
            .instance_dir("profil-test")
            .unwrap()
            .join("resourcepacks");
        assert!(folder.join("FreshAnimations.zip").is_file());
        assert!(folder.join(".eclat-resourcepacks.json").is_file());
        assert!(!folder.join(".eclat-mods.json").exists());
        let listed = list_installed_assets(&paths, "profil-test", AssetKind::ResourcePack)
            .expect("liste");
        assert_eq!(listed.len(), 1);
        assert!(listed[0].present);
        assert_eq!(listed[0].size_bytes, body.len() as u64);
        assert!(remove_asset(&paths, "profil-test", "fresh", AssetKind::ResourcePack)
            .expect("suppression"));
        assert!(!folder.join("FreshAnimations.zip").exists());
        assert!(list_installed_assets(&paths, "profil-test", AssetKind::ResourcePack)
            .expect("liste vide")
            .is_empty());
    }

    #[tokio::test]
    async fn installs_shader_into_shaderpacks_and_refuses_untracked_file() {
        let server = MockServer::start().await;
        let body = b"shader-zip".to_vec();
        let mut payload = version_json(
            "shader",
            "shader-v1",
            "shader.zip",
            &body,
            &server.uri(),
        );
        payload[0]["loaders"] = serde_json::json!(["iris", "optifine"]);
        Mock::given(method("GET"))
            .and(path_regex("^/project/shader/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/shader$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "title": "Shader Test"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/shader.zip$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let folder = paths
            .instance_dir("profil-test")
            .unwrap()
            .join("shaderpacks");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("shader.zip"), b"foreign").unwrap();
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = install_asset(
            &api,
            &paths,
            &profile(LoaderKind::Fabric),
            "shader",
            AssetKind::Shader,
        )
        .await
        .expect_err("fichier inconnu");
        assert!(matches!(error, EclatError::Validation(_)));
        assert_eq!(std::fs::read(folder.join("shader.zip")).unwrap(), b"foreign");

        std::fs::remove_file(folder.join("shader.zip")).unwrap();
        let report = install_asset(
            &api,
            &paths,
            &profile(LoaderKind::Fabric),
            "shader",
            AssetKind::Shader,
        )
        .await
        .expect("installation shader");
        assert_eq!(report.installed.name, "Shader Test");
        assert!(folder.join("shader.zip").is_file());
        assert!(folder.join(".eclat-shaders.json").is_file());
        assert!(list_installed_assets(&paths, "profil-test", AssetKind::ResourcePack)
            .expect("autre dossier")
            .is_empty());
    }

    #[test]
    fn refuses_asset_manifest_traversal() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let secret = directory.path().join("eclat.db");
        std::fs::write(&secret, b"donnees").expect("secret");
        let folder = assets_dir(&paths, "profil-test", AssetKind::Shader).expect("dossier");
        let manifest = AssetManifest {
            version: 1,
            items: vec![InstalledMod {
                project_id: "evil".to_string(),
                version_id: "v1".to_string(),
                version_number: None,
                name: "Evil".to_string(),
                filename: "../../../eclat.db".to_string(),
                sha1: "a".repeat(40),
                installed_at: "2026-01-01T00:00:00Z".to_string(),
                game_version: "26.4".to_string(),
                loader: "iris".to_string(),
                dependencies: Vec::new(),
                size_bytes: 1,
                present: true,
                disabled: false,
            }],
        };
        std::fs::write(
            asset_manifest_path(&folder, AssetKind::Shader),
            serde_json::to_vec(&manifest).expect("json"),
        )
        .expect("manifest");
        assert!(list_installed_assets(&paths, "profil-test", AssetKind::Shader).is_err());
        assert!(remove_asset(&paths, "profil-test", "evil", AssetKind::Shader).is_err());
        assert!(secret.is_file());
    }

    fn raw_version(id: &str, date_published: &str) -> RawVersion {
        serde_json::from_value(serde_json::json!({
            "id": id,
            "project_id": "mod",
            "name": id,
            "version_number": "1.0",
            "date_published": date_published
        }))
        .expect("raw version")
    }

    #[test]
    fn sorts_versions_by_publication_date_newest_first() {
        let mut versions = vec![
            raw_version("middle", "2026-01-02T00:00:00Z"),
            raw_version("oldest", "2025-12-31T00:00:00Z"),
            raw_version("newest", "2026-02-01T12:00:00Z"),
            raw_version("nodate", ""),
        ];
        sort_versions_newest_first(&mut versions);
        let ids: Vec<&str> = versions.iter().map(|version| version.id.as_str()).collect();
        assert_eq!(ids, vec!["newest", "middle", "oldest", "nodate"]);
    }

    fn stored_mod(
        project: &str,
        version: &str,
        version_number: Option<&str>,
        name: &str,
        filename: &str,
        loader: &str,
        game_version: &str,
    ) -> InstalledMod {
        InstalledMod {
            project_id: project.to_string(),
            version_id: version.to_string(),
            version_number: version_number.map(str::to_string),
            name: name.to_string(),
            filename: filename.to_string(),
            sha1: sha1_of(b"jar"),
            installed_at: "2026-01-01T00:00:00Z".to_string(),
            game_version: game_version.to_string(),
            loader: loader.to_string(),
            dependencies: Vec::new(),
            size_bytes: 3,
            present: true,
            disabled: false,
        }
    }

    #[tokio::test]
    async fn check_updates_reports_update_latest_and_incompatible() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/modupdate/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {
                    "id": "modupdate-v1",
                    "project_id": "modupdate",
                    "name": "Mod Update 1.0",
                    "version_number": "1.0",
                    "date_published": "2026-01-01T00:00:00Z",
                    "game_versions": ["26.4"],
                    "loaders": ["fabric"],
                    "dependencies": [],
                    "files": [{
                        "url": "https://cdn.modrinth.com/data/modupdate/a.jar",
                        "filename": "update.jar",
                        "primary": true,
                        "size": 3,
                        "hashes": { "sha1": "a".repeat(40) }
                    }]
                },
                {
                    "id": "modupdate-v2",
                    "project_id": "modupdate",
                    "name": "Mod Update 2.0",
                    "version_number": "2.0",
                    "date_published": "2026-02-01T00:00:00Z",
                    "game_versions": ["26.4"],
                    "loaders": ["fabric"],
                    "dependencies": [],
                    "files": [{
                        "url": "https://cdn.modrinth.com/data/modupdate/a-2.jar",
                        "filename": "update-2.jar",
                        "primary": true,
                        "size": 3,
                        "hashes": { "sha1": "b".repeat(40) }
                    }]
                }
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/modlatest/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": "modlatest-v1",
                "project_id": "modlatest",
                "name": "Mod Latest 1.0",
                "version_number": "1.0",
                "date_published": "2026-01-15T00:00:00Z",
                "game_versions": ["26.4"],
                "loaders": ["fabric"],
                "dependencies": [],
                "files": [{
                    "url": "https://cdn.modrinth.com/data/modlatest/latest.jar",
                    "filename": "latest.jar",
                    "primary": true,
                    "size": 3,
                    "hashes": { "sha1": "c".repeat(40) }
                }]
            }])))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        for filename in ["update.jar", "latest.jar", "other.jar"] {
            std::fs::write(mods.join(filename), b"jar").expect("file");
        }
        write_manifest(
            &mods,
            &ModManifest {
                version: MANIFEST_VERSION,
                mods: vec![
                    stored_mod(
                        "modupdate",
                        "modupdate-v1",
                        Some("1.0"),
                        "Mod Update",
                        "update.jar",
                        "fabric",
                        "26.4",
                    ),
                    stored_mod(
                        "modlatest",
                        "modlatest-v1",
                        None,
                        "Mod Latest",
                        "latest.jar",
                        "fabric",
                        "26.4",
                    ),
                    stored_mod(
                        "modother",
                        "modother-v1",
                        None,
                        "Other Loader",
                        "other.jar",
                        "forge",
                        "26.4",
                    ),
                ],
            },
        )
        .expect("manifest");

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let report = check_mod_updates(&api, &paths, &profile(LoaderKind::Fabric))
            .await
            .expect("check updates");
        assert_eq!(report.checked, 3);
        assert_eq!(report.update_count, 1);
        assert_eq!(report.incompatible_count, 1);
        assert_eq!(report.updates[0].project_id, "modupdate");
        assert_eq!(report.updates[0].status, ModUpdateStatus::Update);
        assert_eq!(
            report.updates[0].latest_version_id.as_deref(),
            Some("modupdate-v2")
        );
        assert_eq!(
            report.updates[0].latest_version_number.as_deref(),
            Some("2.0")
        );
        assert_eq!(
            report.updates[0].latest_file_name.as_deref(),
            Some("update-2.jar")
        );
        assert_eq!(report.updates[0].current_version_number.as_deref(), Some("1.0"));

        let latest = report
            .updates
            .iter()
            .find(|entry| entry.project_id == "modlatest")
            .expect("latest entry");
        assert_eq!(latest.status, ModUpdateStatus::Latest);
        assert_eq!(latest.current_version_number.as_deref(), Some("1.0"));
        let incompatible = report
            .updates
            .iter()
            .find(|entry| entry.project_id == "modother")
            .expect("incompatible entry");
        assert_eq!(incompatible.status, ModUpdateStatus::Incompatible);
        assert!(incompatible.latest_version_id.is_none());

        let report = check_mod_updates(&api, &paths, &profile(LoaderKind::Quilt))
            .await
            .expect("check updates for another loader");
        assert_eq!(report.update_count, 0);
        assert_eq!(report.incompatible_count, 3);
    }

    #[tokio::test]
    async fn update_mod_replaces_previous_file_and_records_version_number() {
        let server = MockServer::start().await;
        let body = b"new-mod-jar".to_vec();
        let mut payload = version_json("mod", "v2", "mod-2.jar", &body, &server.uri());
        payload[0]["version_number"] = serde_json::json!("2.0");
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Mod"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/mod-2.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"old-jar").expect("old file");
        let mut old = stored_mod("mod", "v1", Some("1.0"), "Mod", "mod.jar", "fabric", "26.4");
        old.sha1 = sha1_of(b"old-jar");
        old.size_bytes = 7;
        write_manifest(
            &mods,
            &ModManifest {
                version: MANIFEST_VERSION,
                mods: vec![old],
            },
        )
        .expect("manifest");

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = update_mod(&api, &paths, &profile(LoaderKind::Fabric), "absent")
            .await
            .expect_err("unknown project");
        assert!(error.to_string().contains("pas installé"), "{error}");

        let report = update_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod")
            .await
            .expect("update mod");
        assert_eq!(report.installed.version_id, "v2");
        assert_eq!(report.installed.version_number.as_deref(), Some("2.0"));
        assert!(!mods.join("mod.jar").exists(), "ancien fichier conservé");
        assert!(mods.join("mod-2.jar").is_file());
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].version_number.as_deref(), Some("2.0"));
        assert_eq!(listed[0].filename, "mod-2.jar");
    }

    #[tokio::test]
    async fn refuses_to_update_or_remove_a_modified_file() {
        let server = MockServer::start().await;
        let body = b"new-jar".to_vec();
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(version_json(
                "mod",
                "v2",
                "mod-2.jar",
                &body,
                &server.uri(),
            )))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/mod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Mod"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/mod-2.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        std::fs::write(mods.join("mod.jar"), b"edited-by-player").expect("modified file");
        let mut stored = stored_mod("mod", "v1", Some("1.0"), "Mod", "mod.jar", "fabric", "26.4");
        stored.sha1 = sha1_of(b"original-jar");
        stored.size_bytes = 12;
        write_manifest(
            &mods,
            &ModManifest {
                version: MANIFEST_VERSION,
                mods: vec![stored],
            },
        )
        .expect("manifest");

        let error = remove_mod(&paths, "profil-test", "mod").expect_err("must refuse removal");
        assert!(
            error.to_string().contains("modifié manuellement"),
            "message inattendu : {error}"
        );
        assert_eq!(
            std::fs::read(mods.join("mod.jar")).expect("read"),
            b"edited-by-player"
        );
        assert_eq!(list_installed_mods(&paths, "profil-test").expect("list").len(), 1);

        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let error = update_mod(&api, &paths, &profile(LoaderKind::Fabric), "mod")
            .await
            .expect_err("must refuse update");
        assert!(
            error.to_string().contains("modifié manuellement"),
            "message inattendu : {error}"
        );
        assert_eq!(
            std::fs::read(mods.join("mod.jar")).expect("read"),
            b"edited-by-player"
        );
        assert!(!mods.join("mod-2.jar").exists());
        let listed = list_installed_mods(&paths, "profil-test").expect("list");
        assert_eq!(listed[0].version_id, "v1");

        // Même contrôle pour les packs de textures et shaders suivis.
        let folder = assets_dir(&paths, "profil-test", AssetKind::ResourcePack).expect("assets");
        std::fs::write(folder.join("pack.zip"), b"edited-pack").expect("modified pack");
        let mut asset = stored_mod("pack", "pack-v1", None, "Pack", "pack.zip", "resourcepack", "26.4");
        asset.sha1 = sha1_of(b"original-pack");
        asset.size_bytes = 12;
        write_asset_manifest(
            &folder,
            AssetKind::ResourcePack,
            &AssetManifest {
                version: MANIFEST_VERSION,
                items: vec![asset],
            },
        )
        .expect("asset manifest");
        let error = remove_asset(&paths, "profil-test", "pack", AssetKind::ResourcePack)
            .expect_err("must refuse asset removal");
        assert!(error.to_string().contains("modifié manuellement"), "{error}");
        assert_eq!(std::fs::read(folder.join("pack.zip")).expect("read"), b"edited-pack");
        assert_eq!(
            list_installed_assets(&paths, "profil-test", AssetKind::ResourcePack)
                .expect("list assets")
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn leaves_an_incompatible_pinned_dependency_unresolved() {
        let server = MockServer::start().await;
        let root_body = b"root-mod-jar".to_vec();
        let dep_body = b"dep-jar".to_vec();
        Mock::given(method("GET"))
            .and(path_regex("^/project/rootmod/version$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": "root-v1",
                "project_id": "rootmod",
                "name": "Root 1.0",
                "version_number": "1.0",
                "game_versions": ["26.4"],
                "loaders": ["fabric"],
                "dependencies": [{
                    "version_id": "dep-pinned",
                    "project_id": "depmod",
                    "dependency_type": "required"
                }],
                "files": [{
                    "url": format!("{}/files/root.jar", server.uri()),
                    "filename": "root.jar",
                    "primary": true,
                    "size": root_body.len(),
                    "hashes": { "sha1": sha1_of(&root_body) }
                }]
            }])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/project/rootmod$"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"title": "Root"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/version/dep-pinned$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": "dep-pinned",
                "project_id": "depmod",
                "name": "Dependency 1.0",
                "version_number": "1.0",
                "game_versions": ["1.20.1"],
                "loaders": ["fabric"],
                "dependencies": [],
                "files": [{
                    "url": format!("{}/files/dep.jar", server.uri()),
                    "filename": "dep.jar",
                    "primary": true,
                    "size": dep_body.len(),
                    "hashes": { "sha1": sha1_of(&dep_body) }
                }]
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/root.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(root_body.clone()))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex("^/files/dep.jar$"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(dep_body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let api =
            ModrinthClient::with_base_url(ModrinthClient::http_client().unwrap(), server.uri());
        let report = install_mod(&api, &paths, &profile(LoaderKind::Fabric), "rootmod")
            .await
            .expect("install root");
        assert_eq!(report.installed.project_id, "rootmod");
        assert!(report.dependencies.is_empty());
        assert_eq!(report.unresolved.len(), 1);
        assert!(
            report.unresolved[0].contains("depmod")
                && report.unresolved[0].contains("compatible"),
            "raison inattendue : {}",
            report.unresolved[0]
        );
        let mods = mods_dir(&paths, "profil-test").expect("mods");
        assert!(mods.join("root.jar").is_file());
        assert!(!mods.join("dep.jar").exists());
    }
}
