use std::path::{Path, PathBuf};

use crate::error::EclatError;

pub const APP_DIR_NAME: &str = "EclatLauncher";

#[derive(Debug, Clone)]
pub struct AppPaths {
    root: PathBuf,
}

impl AppPaths {
    /// Resolve the per-user data directory. The folder name deliberately has no
    /// accent so Java and third-party tools never meet an encoding problem.
    pub fn resolve() -> Result<Self, EclatError> {
        let root = if cfg!(windows) {
            let appdata = std::env::var_os("APPDATA").ok_or_else(|| {
                EclatError::Validation("Le dossier APPDATA est introuvable.".to_string())
            })?;
            PathBuf::from(appdata).join(APP_DIR_NAME)
        } else if cfg!(target_os = "macos") {
            let home = std::env::var_os("HOME").ok_or_else(|| {
                EclatError::Validation("Le dossier personnel est introuvable.".to_string())
            })?;
            PathBuf::from(home)
                .join("Library/Application Support")
                .join(APP_DIR_NAME)
        } else {
            let data = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
                })
                .ok_or_else(|| {
                    EclatError::Validation(
                        "Le dossier de données utilisateur est introuvable.".to_string(),
                    )
                })?;
            data.join(APP_DIR_NAME)
        };

        Ok(Self { root })
    }

    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn db_file(&self) -> PathBuf {
        self.root.join("eclat.db")
    }

    pub fn instances_dir(&self) -> PathBuf {
        self.root.join("instances")
    }

    pub fn shared_dir(&self) -> PathBuf {
        self.root.join("shared")
    }

    pub fn versions_dir(&self) -> PathBuf {
        self.shared_dir().join("versions")
    }

    pub fn version_dir(&self, version_id: &str) -> Result<PathBuf, EclatError> {
        validate_file_component(version_id)?;
        Ok(self.versions_dir().join(version_id))
    }

    pub fn natives_dir(&self, version_id: &str) -> Result<PathBuf, EclatError> {
        Ok(self.version_dir(version_id)?.join("natives"))
    }

    pub fn log_configs_dir(&self) -> PathBuf {
        self.assets_dir().join("log_configs")
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.shared_dir().join("assets")
    }

    pub fn libraries_dir(&self) -> PathBuf {
        self.shared_dir().join("libraries")
    }

    pub fn java_dir(&self) -> PathBuf {
        self.shared_dir().join("java")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.root.join("cache")
    }

    pub fn ensure(&self) -> Result<(), EclatError> {
        let directories = [
            self.root.clone(),
            self.instances_dir(),
            self.versions_dir(),
            self.assets_dir(),
            self.libraries_dir(),
            self.java_dir(),
            self.backups_dir(),
            self.logs_dir(),
            self.cache_dir(),
        ];
        for directory in directories {
            std::fs::create_dir_all(directory)?;
        }
        Ok(())
    }

    /// Every profile folder must stay under `instances/`. The identifier is
    /// restricted to ASCII to make traversal impossible on Windows and Linux.
    pub fn instance_dir(&self, profile_id: &str) -> Result<PathBuf, EclatError> {
        validate_id(profile_id)?;
        Ok(self.instances_dir().join(profile_id))
    }
}

/// Validate a single path component that comes from external metadata
/// (Minecraft version id, Java runtime component). It rejects traversal,
/// control characters and Windows reserved device names.
pub fn validate_file_component(value: &str) -> Result<(), EclatError> {
    if value.is_empty() || value.len() > 128 {
        return Err(EclatError::Validation(
            "Le nom de dossier est vide ou trop long.".to_string(),
        ));
    }
    if value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
        || value.chars().any(|character| {
            character.is_control() || matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*')
        })
    {
        return Err(EclatError::Validation(
            "Le nom de dossier contient des caractères interdits.".to_string(),
        ));
    }
    if value.ends_with('.') || value.ends_with(' ') {
        return Err(EclatError::Validation(
            "Le nom de dossier ne peut pas finir par un point ou un espace.".to_string(),
        ));
    }
    let stem = value
        .split('.')
        .next()
        .unwrap_or(value)
        .to_ascii_uppercase();
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if RESERVED.contains(&stem.as_str()) {
        return Err(EclatError::Validation(
            "Ce nom de dossier est réservé par Windows.".to_string(),
        ));
    }
    Ok(())
}

/// Validate a relative path built from external metadata, such as a Maven
/// artifact path. It must stay below the directory chosen by the caller.
pub fn validate_relative_path(value: &str) -> Result<(), EclatError> {
    if value.is_empty()
        || value.starts_with('/')
        || value.starts_with('\\')
        || value.contains('\\')
        || value.contains(':')
    {
        return Err(EclatError::Validation(
            "Le chemin de fichier externe est invalide.".to_string(),
        ));
    }
    for component in value.split('/') {
        validate_file_component(component)?;
    }
    Ok(())
}

pub fn validate_id(id: &str) -> Result<(), EclatError> {
    if id.is_empty() || id.len() > 64 {
        return Err(EclatError::Validation(
            "L'identifiant du profil est vide ou trop long.".to_string(),
        ));
    }
    if !id
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
    {
        return Err(EclatError::Validation(
            "L'identifiant du profil contient des caractères interdits.".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        assert!(validate_id("../evil").is_err());
        assert!(validate_id("a/b").is_err());
        assert!(validate_id("a\\b").is_err());
        assert!(validate_id("").is_err());
        assert!(validate_id("profil..").is_err());
    }

    #[test]
    fn accepts_uuid_identifiers() {
        assert!(validate_id("6f1c2a3e-4b5d-4e6f-8a9b-0c1d2e3f4a5b").is_ok());
    }

    #[test]
    fn instance_directory_stays_inside_root() {
        let paths = AppPaths::with_root("/tmp/eclat-test");
        let instance = paths.instance_dir("profil-1").expect("valid id");
        assert!(instance.starts_with(paths.instances_dir()));
        assert!(paths.instance_dir("../escape").is_err());
    }

    #[test]
    fn version_directory_rejects_traversal_and_reserved_names() {
        let paths = AppPaths::with_root("/tmp/eclat-test");
        assert!(paths.version_dir("26.4").is_ok());
        assert!(paths.version_dir("1.14 Pre-Release 5").is_ok());
        assert!(paths.version_dir("../escape").is_err());
        assert!(paths.version_dir("CON").is_err());
        assert!(paths.version_dir("name.").is_err());
    }

    #[test]
    fn relative_artifact_paths_stay_inside_the_library_root() {
        assert!(validate_relative_path("org/example/lib/1.0/lib-1.0.jar").is_ok());
        assert!(validate_relative_path("../escape.jar").is_err());
        assert!(validate_relative_path("org/../../escape.jar").is_err());
        assert!(validate_relative_path("C:/Windows/escape.jar").is_err());
        assert!(validate_relative_path("org//lib.jar").is_err());
        assert!(validate_relative_path("org/./lib.jar").is_err());
    }

    #[test]
    fn rejects_windows_forbidden_characters_and_ads() {
        for value in ["evil:stream", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b"] {
            assert!(validate_file_component(value).is_err(), "{value}");
        }
        assert!(validate_file_component("mod-1.0+build.jar").is_ok());
    }
}
