//! Loaders Fabric et Quilt : métadonnées officielles, installation et
//! préparation du lancement.
//!
//! Forge et NeoForge ne sont pas pris en charge : leur installateur Java
//! modifie la version elle-même et demande un travail séparé.

pub mod install;
pub mod merge;
pub mod meta;

use std::path::PathBuf;

use core_profiles::model::Profile;
use eclat_core::{
    error::EclatError,
    paths::{validate_file_component, validate_id, AppPaths},
};
use serde::{Deserialize, Serialize};

pub use install::{install_loader_profile, LoaderInstall};
pub use meta::{fetch_loader_versions, is_supported, LoaderVersion};

/// Identifiant déterministe de la version installée, au format officiel des
/// loaders : `fabric-loader-0.17.2-26.4`.
pub fn loader_version_id(profile: &Profile, loader_version: &str) -> String {
    format!(
        "{}-loader-{}-{}",
        profile.loader.as_str(),
        loader_version.trim(),
        profile.mc_version.trim()
    )
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderMarker {
    pub profile_id: String,
    pub mc_version: String,
    pub loader: String,
    pub loader_version: String,
    pub version_id: String,
}

fn marker_path(paths: &AppPaths, profile_id: &str) -> Result<PathBuf, EclatError> {
    validate_id(profile_id)?;
    Ok(paths
        .versions_dir()
        .join(format!(".eclat-loader-{profile_id}.json")))
}

pub fn read_loader_marker(
    paths: &AppPaths,
    profile_id: &str,
) -> Result<Option<LoaderMarker>, EclatError> {
    let path = marker_path(paths, profile_id)?;
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(&path)?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| EclatError::Internal(format!("Marqueur de loader illisible : {error}")))
}

pub(crate) fn write_loader_marker(
    paths: &AppPaths,
    profile: &Profile,
    loader_version: &str,
    version_id: &str,
) -> Result<(), EclatError> {
    validate_file_component(version_id)?;
    let marker = LoaderMarker {
        profile_id: profile.id.clone(),
        mc_version: profile.mc_version.trim().to_string(),
        loader: profile.loader.as_str().to_string(),
        loader_version: loader_version.trim().to_string(),
        version_id: version_id.to_string(),
    };
    let path = marker_path(paths, &profile.id)?;
    std::fs::create_dir_all(paths.versions_dir())?;
    let bytes = serde_json::to_vec_pretty(&marker)
        .map_err(|error| EclatError::Internal(format!("Marqueur illisible : {error}")))?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes)?;
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    std::fs::rename(&temporary, &path)?;
    Ok(())
}

fn ensure_installed(paths: &AppPaths, version_id: &str) -> Result<(), EclatError> {
    let path = paths
        .version_dir(version_id)?
        .join(format!("{version_id}.json"));
    if path.is_file() {
        Ok(())
    } else {
        Err(EclatError::NotFound(format!(
            "La version {version_id} n'est pas installée. Installe-la depuis l'onglet Versions."
        )))
    }
}

/// Retrouve la version exacte à lancer pour un profil avec loader.
/// Aucune devinette : soit la version demandée est installée, soit le marqueur
/// écrit lors de l'installation correspond au profil actuel.
pub fn loader_version_id_for_profile(
    paths: &AppPaths,
    profile: &Profile,
) -> Result<String, EclatError> {
    if !is_supported(profile.loader) {
        return Err(EclatError::Validation(format!(
            "Le loader {} n'est pas encore pris en charge.",
            meta::loader_label(profile.loader)
        )));
    }
    match &profile.loader_version {
        Some(version) if !version.trim().is_empty() => {
            let id = loader_version_id(profile, version);
            ensure_installed(paths, &id)?;
            Ok(id)
        }
        _ => {
            let marker = read_loader_marker(paths, &profile.id)?.ok_or_else(|| {
                EclatError::NotFound(
                    "Le loader n'est pas encore installé pour ce profil. Lance une installation depuis l'onglet Versions."
                        .to_string(),
                )
            })?;
            if marker.mc_version != profile.mc_version.trim()
                || marker.loader != profile.loader.as_str()
            {
                return Err(EclatError::NotFound(
                    "La version ou le loader du profil a changé. Réinstalle le loader avant de lancer."
                        .to_string(),
                ));
            }
            ensure_installed(paths, &marker.version_id)?;
            Ok(marker.version_id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_profiles::model::LoaderKind;

    fn profile(loader: LoaderKind, loader_version: Option<&str>) -> Profile {
        Profile {
            id: "profil-1".to_string(),
            name: "Profil".to_string(),
            description: String::new(),
            mc_version: "26.4".to_string(),
            loader,
            loader_version: loader_version.map(str::to_string),
            ram_mb: 4096,
            game_dir: "instances/profil-1".to_string(),
            icon: None,
            cover: None,
            created_at: "2026-12-01T00:00:00Z".to_string(),
            updated_at: "2026-12-01T00:00:00Z".to_string(),
            last_played_at: None,
        }
    }

    #[test]
    fn builds_the_official_version_id() {
        let fabric = profile(LoaderKind::Fabric, Some("0.17.2"));
        assert_eq!(
            loader_version_id(&fabric, "0.17.2"),
            "fabric-loader-0.17.2-26.4"
        );
        let quilt = profile(LoaderKind::Quilt, None);
        assert_eq!(
            loader_version_id(&quilt, "0.27.0"),
            "quilt-loader-0.27.0-26.4"
        );
    }

    #[test]
    fn requires_a_real_installation_before_launching() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let profile = profile(LoaderKind::Fabric, None);
        let error = loader_version_id_for_profile(&paths, &profile).expect_err("not installed");
        assert!(error.to_string().contains("pas encore installé"));
    }

    #[test]
    fn reads_the_marker_of_the_current_profile() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let profile = profile(LoaderKind::Fabric, None);
        let version_id = loader_version_id(&profile, "0.17.2");
        let version_dir = paths.version_dir(&version_id).expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("dir");
        std::fs::write(version_dir.join(format!("{version_id}.json")), b"{}").expect("json");
        write_loader_marker(&paths, &profile, "0.17.2", &version_id).expect("marker");

        assert_eq!(
            loader_version_id_for_profile(&paths, &profile).expect("installed"),
            version_id
        );
    }

    #[test]
    fn refuses_a_marker_from_another_minecraft_version() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let profile = profile(LoaderKind::Fabric, None);
        let version_id = loader_version_id(&profile, "0.17.2");
        let version_dir = paths.version_dir(&version_id).expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("dir");
        std::fs::write(version_dir.join(format!("{version_id}.json")), b"{}").expect("json");
        write_loader_marker(&paths, &profile, "0.17.2", &version_id).expect("marker");

        let mut changed = profile.clone();
        changed.mc_version = "26.5".to_string();
        let error = loader_version_id_for_profile(&paths, &changed).expect_err("mismatch");
        assert!(error.to_string().contains("a changé"));
    }

    #[test]
    fn refuses_forge_and_neoforge() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        for loader in [LoaderKind::Forge, LoaderKind::NeoForge] {
            let error = loader_version_id_for_profile(&paths, &profile(loader, None))
                .expect_err("unsupported");
            assert!(error.to_string().contains("pas encore pris en charge"));
        }
    }
}
