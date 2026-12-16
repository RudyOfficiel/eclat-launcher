//! Loaders Fabric, Quilt, Forge et NeoForge : métadonnées officielles,
//! installation et préparation du lancement.
//!
//! Fabric et Quilt utilisent leurs métadonnées JSON. Forge et NeoForge passent
//! par leur installateur officiel Java, puis leur profil est fusionné avec la
//! version Vanilla pour produire un JSON directement lançable.

pub mod install;
mod installer;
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

/// Identifiant déterministe de la version installée pour un loader :
/// `fabric-loader-0.17.2-26.4`, `forge-loader-67.0.5-26.4`.
pub fn loader_version_id(profile: &Profile, loader_version: &str) -> String {
    format!(
        "{}-loader-{}-{}",
        profile.loader.as_str(),
        loader_version.trim(),
        profile.mc_version.trim()
    )
}

/// Versions de Minecraft et de loader rattachées à un profil : la version
/// Vanilla de base, la version fusionnée du loader et celle inscrite dans le
/// marqueur du profil. Sert au nettoyage lors de la suppression d'un profil.
pub fn profile_version_ids(paths: &AppPaths, profile: &Profile) -> Vec<String> {
    let mut versions = Vec::new();
    let base = profile.mc_version.trim();
    if !base.is_empty() {
        versions.push(base.to_string());
    }
    if profile.loader != core_profiles::model::LoaderKind::Vanilla {
        if let Some(loader_version) = profile
            .loader_version
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            versions.push(loader_version_id(profile, loader_version));
        }
        if let Ok(Some(marker)) = read_loader_marker(paths, &profile.id) {
            let version_id = marker.version_id.trim();
            if marker.profile_id == profile.id && !version_id.is_empty() {
                versions.push(version_id.to_string());
            }
        }
    }
    versions.sort();
    versions.dedup();
    versions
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
    if std::fs::metadata(&path)?.len() > 64 * 1024 {
        return Err(EclatError::Internal(
            "Marqueur de loader illisible.".to_string(),
        ));
    }
    let bytes = std::fs::read(&path)?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| EclatError::Internal("Marqueur de loader illisible.".to_string()))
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
        .map_err(|_| EclatError::Internal("Marqueur illisible.".to_string()))?;
    let temporary = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    std::fs::write(&temporary, bytes)?;
    let _ = std::fs::remove_file(&backup);
    let had_previous = path.exists();
    if had_previous {
        std::fs::rename(&path, &backup)?;
    }
    if std::fs::rename(&temporary, &path).is_err() {
        let _ = std::fs::remove_file(&temporary);
        if had_previous {
            let _ = std::fs::rename(&backup, &path);
        }
        return Err(EclatError::Internal(
            "Le marqueur de loader n'a pas pu être enregistré.".to_string(),
        ));
    }
    let _ = std::fs::remove_file(&backup);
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
            if marker.profile_id != profile.id
                || marker.mc_version != profile.mc_version.trim()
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
            player_name: None,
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
    fn refuses_a_marker_written_for_another_profile() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let profile = profile(LoaderKind::Fabric, None);
        let version_id = loader_version_id(&profile, "0.17.2");
        let version_dir = paths.version_dir(&version_id).expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("dir");
        std::fs::write(version_dir.join(format!("{version_id}.json")), b"{}").expect("json");
        let path = marker_path(&paths, &profile.id).expect("marker path");
        let foreign = LoaderMarker {
            profile_id: "autre-profil".to_string(),
            mc_version: "26.4".to_string(),
            loader: "fabric".to_string(),
            loader_version: "0.17.2".to_string(),
            version_id: version_id.clone(),
        };
        std::fs::write(path, serde_json::to_vec(&foreign).expect("json")).expect("marker");

        assert!(loader_version_id_for_profile(&paths, &profile).is_err());
        assert_eq!(profile_version_ids(&paths, &profile), vec!["26.4"]);
    }

    #[test]
    fn accepts_forge_and_neoforge_but_requires_installation() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        for loader in [LoaderKind::Forge, LoaderKind::NeoForge] {
            let error = loader_version_id_for_profile(&paths, &profile(loader, None))
                .expect_err("not installed");
            assert!(error.to_string().contains("pas encore installé"));
        }
        assert_eq!(
            loader_version_id(&profile(LoaderKind::Forge, Some("67.0.5")), "67.0.5"),
            "forge-loader-67.0.5-26.4"
        );
        assert_eq!(
            loader_version_id(
                &profile(LoaderKind::NeoForge, Some("26.4.0.34-beta")),
                "26.4.0.34-beta"
            ),
            "neoforge-loader-26.4.0.34-beta-26.4"
        );
    }

    #[test]
    fn lists_base_marker_and_loader_versions_for_cleanup() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let vanilla = profile(LoaderKind::Vanilla, None);
        assert_eq!(profile_version_ids(&paths, &vanilla), vec!["26.4"]);

        let mut forge = profile(LoaderKind::Forge, Some("67.0.5"));
        forge.id = "profil-forge".to_string();
        write_loader_marker(&paths, &forge, "67.0.5", "forge-loader-67.0.5-26.4").expect("marker");
        assert_eq!(
            profile_version_ids(&paths, &forge),
            vec!["26.4", "forge-loader-67.0.5-26.4"]
        );

        // Un marqueur d'une autre version de loader est aussi nettoyé.
        write_loader_marker(&paths, &forge, "67.0.4", "forge-loader-67.0.4-26.4")
            .expect("second marker");
        assert_eq!(
            profile_version_ids(&paths, &forge),
            vec![
                "26.4",
                "forge-loader-67.0.4-26.4",
                "forge-loader-67.0.5-26.4"
            ]
        );

        let mut without_loader_version = forge.clone();
        without_loader_version.loader_version = None;
        assert_eq!(
            profile_version_ids(&paths, &without_loader_version),
            vec!["26.4", "forge-loader-67.0.4-26.4"]
        );
    }
}
