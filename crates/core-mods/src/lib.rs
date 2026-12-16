//! Mods Modrinth : recherche publique, installation vérifiée et suivi local.
//!
//! L'API Modrinth ne demande pas de clé. Chaque fichier est vérifié par SHA-1
//! avant d'être écrit dans le dossier `mods` de l'instance. Le manifeste
//! `.eclat-mods.json` garde la trace de ce qu'Éclat a installé : un fichier
//! inconnu n'est jamais écrasé silencieusement.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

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
            .map_err(|error| EclatError::Internal(format!("Réseau Modrinth : {error}")))?;
        let status = response.status();
        if !status.is_success() {
            return Err(EclatError::Internal(format!(
                "Modrinth a répondu {} pour cette demande.",
                status.as_u16()
            )));
        }
        response
            .json::<T>()
            .await
            .map_err(|error| EclatError::Internal(format!("Réponse Modrinth illisible : {error}")))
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
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub installed: InstalledMod,
    pub dependencies: Vec<InstalledMod>,
    /// Dépendances requises qui n'ont pas pu être résolues, avec la raison.
    pub unresolved: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ModManifest {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    mods: Vec<InstalledMod>,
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
    loaders: Vec<String>,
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
    let limit = limit.clamp(1, 20);
    // Sans texte de recherche, Modrinth classe par nombre de téléchargements :
    // l'onglet Mods met ainsi en avant les mods les plus populaires.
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
            ("facets", build_facets(version, loader)),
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
    let raw: RawSearchResult = response
        .json()
        .await
        .map_err(|error| EclatError::Internal(format!("Réponse Modrinth illisible : {error}")))?;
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
                icon_url: hit.icon_url,
                downloads: hit.downloads,
                categories: hit.categories,
                versions: hit.versions,
            })
            .collect(),
        total_hits: raw.total_hits,
        offset: offset,
        limit,
    })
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
    let bytes = std::fs::read(&path)?;
    let mut manifest: ModManifest = serde_json::from_slice(&bytes).map_err(|error| {
        EclatError::Validation(format!(
            "Le fichier {MANIFEST_FILE} est illisible : {error}. Répare-le ou supprime-le."
        ))
    })?;
    manifest.version = MANIFEST_VERSION;
    Ok(manifest)
}

fn write_manifest(mods: &Path, manifest: &ModManifest) -> Result<(), EclatError> {
    let path = manifest_path(mods);
    let temporary = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(manifest)?;
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, &path)?;
    Ok(())
}

fn sha1_file(path: &Path) -> Result<String, EclatError> {
    use sha1::{Digest, Sha1};
    let bytes = std::fs::read(path)?;
    let mut hasher = Sha1::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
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
    response
        .json::<Vec<RawVersion>>()
        .await
        .map_err(|error| EclatError::Internal(format!("Réponse Modrinth illisible : {error}")))
}

async fn fetch_version(api: &ModrinthClient, version_id: &str) -> Result<RawVersion, EclatError> {
    api.get_json::<RawVersion>(&format!("{}/version/{version_id}", api.base_url()))
        .await
}

async fn project_title(api: &ModrinthClient, project: &str) -> Option<String> {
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
    label: &str,
) -> Result<u64, EclatError> {
    let downloader = Downloader::new(1)?;
    downloader
        .download_all(
            vec![DownloadTask {
                url: file.url.clone(),
                destination: destination.to_path_buf(),
                sha1: file.hashes.sha1.clone(),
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
    Ok(size)
}

fn ensure_filename(filename: &str) -> Result<(), EclatError> {
    validate_file_component(filename)?;
    if filename.starts_with('.') {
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
    if project_id.is_empty() {
        return Err(EclatError::Validation(
            "Le projet Modrinth est vide.".to_string(),
        ));
    }
    let mods = mods_dir(paths, &profile.id)?;
    let mut manifest = read_manifest(&mods)?;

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
        let file = pick_file(&version)?;
        ensure_filename(&file.filename)?;
        let destination = mods.join(&file.filename);
        let expected_sha1 = file.hashes.sha1.clone().unwrap_or_default();
        let previous = manifest
            .mods
            .iter()
            .find(|entry| entry.project_id == version.project_id)
            .cloned();

        // Une mise à jour peut changer le nom du fichier : l'ancien est retiré
        // pour ne pas laisser deux versions du même mod dans le dossier.
        if let Some(previous) = &previous {
            if previous.filename != file.filename {
                let old_file = mods.join(&previous.filename);
                if old_file.is_file() {
                    std::fs::remove_file(&old_file)?;
                }
            }
        }

        if destination.exists() {
            let same_content = previous
                .as_ref()
                .map(|entry| entry.sha1.eq_ignore_ascii_case(&expected_sha1))
                .unwrap_or(false);
            if !same_content {
                let known = previous.is_some();
                if !known {
                    return Err(EclatError::Validation(format!(
                        "Le fichier {} existe déjà et n'a pas été installé par Éclat. Renomme-le ou supprime-le avant d'installer ce mod.",
                        file.filename
                    )));
                }
                std::fs::remove_file(&destination)?;
            }
        }

        if !destination.exists() {
            let label = format!("{} ({})", version.project_id, file.filename);
            download_mod_file(&destination, file, &label).await?;
        }

        if !expected_sha1.is_empty() {
            let actual = sha1_file(&destination)?;
            if !actual.eq_ignore_ascii_case(&expected_sha1) {
                let _ = std::fs::remove_file(&destination);
                return Err(EclatError::Validation(format!(
                    "Le fichier {} ne correspond pas à l'empreinte SHA-1 de Modrinth.",
                    file.filename
                )));
            }
        }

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

        let entry = InstalledMod {
            project_id: version.project_id.clone(),
            version_id: version.id.clone(),
            name: title,
            filename: file.filename.clone(),
            sha1: if expected_sha1.is_empty() {
                sha1_file(&destination)?
            } else {
                expected_sha1
            },
            installed_at: chrono::Utc::now().to_rfc3339(),
            game_version: profile.mc_version.clone(),
            loader: loader.to_string(),
            dependencies: dependencies.clone(),
            size_bytes: std::fs::metadata(&destination)
                .map(|metadata| metadata.len())
                .unwrap_or(0),
            present: true,
        };

        manifest
            .mods
            .retain(|existing| existing.project_id != entry.project_id);
        manifest.mods.push(entry.clone());
        write_manifest(&mods, &manifest)?;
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
                Some(version_id) => fetch_version(api, &version_id).await,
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
    let manifest = read_manifest(&mods)?;
    let mut entries = manifest.mods;
    for entry in &mut entries {
        let path = mods.join(&entry.filename);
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

/// Supprime un mod suivi : le fichier puis l'entrée du manifeste.
pub fn remove_mod(
    paths: &AppPaths,
    profile_id: &str,
    project_id: &str,
) -> Result<bool, EclatError> {
    let mods = mods_dir(paths, profile_id)?;
    let mut manifest = read_manifest(&mods)?;
    let Some(position) = manifest
        .mods
        .iter()
        .position(|entry| entry.project_id == project_id)
    else {
        return Ok(false);
    };
    let entry = manifest.mods.remove(position);
    let path = mods.join(&entry.filename);
    if path.is_file() {
        std::fs::remove_file(&path)?;
    }
    write_manifest(&mods, &manifest)?;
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
                name: "Mod".to_string(),
                filename: "mod.jar".to_string(),
                sha1: sha1_of(b"jar"),
                installed_at: "2026-01-01T00:00:00Z".to_string(),
                game_version: "26.4".to_string(),
                loader: "fabric".to_string(),
                dependencies: Vec::new(),
                size_bytes: 3,
                present: true,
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
                    name: "Mod".to_string(),
                    filename: "mod.jar".to_string(),
                    sha1: sha1_of(b"old-jar"),
                    installed_at: "2026-01-01T00:00:00Z".to_string(),
                    game_version: "26.4".to_string(),
                    loader: "fabric".to_string(),
                    dependencies: Vec::new(),
                    size_bytes: 7,
                    present: true,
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
}
