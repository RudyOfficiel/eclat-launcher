use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{db::Database, error::EclatError};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: Theme,
    pub accent: String,
    pub language: String,
    pub animations: bool,
    pub sounds: bool,
    pub badges_enabled: bool,
    pub onboarding_completed: bool,
    pub minecraft_dir: Option<String>,
    pub profiles_dir: Option<String>,
    pub default_ram_mb: u32,
    pub java_path: Option<String>,
    pub local_username: String,
    pub jvm_args: String,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub fullscreen: bool,
    pub max_concurrent_downloads: u8,
    pub download_limit_kbps: Option<u32>,
    pub check_updates: bool,
    pub telemetry: bool,
    pub advanced_mode: bool,
    pub close_launcher_on_game_start: bool,
    pub auto_backup_enabled: bool,
    pub selected_skin_id: Option<String>,
    pub seen_changelog_version: Option<String>,
    pub active_profile_id: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            accent: "#f5a524".to_string(),
            language: "fr".to_string(),
            animations: true,
            sounds: true,
            badges_enabled: true,
            onboarding_completed: false,
            minecraft_dir: None,
            profiles_dir: None,
            default_ram_mb: 4096,
            java_path: None,
            local_username: "Joueur".to_string(),
            jvm_args: String::new(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: false,
            max_concurrent_downloads: 8,
            download_limit_kbps: None,
            check_updates: true,
            telemetry: false,
            advanced_mode: false,
            close_launcher_on_game_start: false,
            auto_backup_enabled: true,
            selected_skin_id: None,
            seen_changelog_version: None,
            active_profile_id: None,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), EclatError> {
        if !is_hex_color(&self.accent) {
            return Err(EclatError::Validation(
                "La couleur d'accent doit être au format #RRGGBB.".to_string(),
            ));
        }
        if self.language != "fr" && self.language != "en" {
            return Err(EclatError::Validation(
                "La langue sélectionnée n'est pas prise en charge.".to_string(),
            ));
        }
        if !(1024..=65536).contains(&self.default_ram_mb) {
            return Err(EclatError::Validation(
                "La RAM par défaut doit être comprise entre 1024 et 65536 Mo.".to_string(),
            ));
        }
        if !(320..=7680).contains(&self.resolution_width)
            || !(240..=4320).contains(&self.resolution_height)
        {
            return Err(EclatError::Validation(
                "La résolution du jeu est hors limites.".to_string(),
            ));
        }
        if !(1..=16).contains(&self.max_concurrent_downloads) {
            return Err(EclatError::Validation(
                "Le nombre de téléchargements simultanés doit être compris entre 1 et 16."
                    .to_string(),
            ));
        }
        if let Some(limit) = self.download_limit_kbps {
            if !(64..=1_000_000).contains(&limit) {
                return Err(EclatError::Validation(
                    "La limite de téléchargement doit être comprise entre 64 et 1 000 000 Ko/s."
                        .to_string(),
                ));
            }
        }
        if self.jvm_args.chars().count() > 4096 {
            return Err(EclatError::Validation(
                "Les arguments JVM sont trop longs.".to_string(),
            ));
        }
        for (label, value) in [
            ("Le chemin de Java", self.java_path.as_deref()),
            ("Le dossier Minecraft", self.minecraft_dir.as_deref()),
            ("Le dossier des profils", self.profiles_dir.as_deref()),
        ] {
            if let Some(path) = value {
                if path.chars().count() > 1024
                    || path.chars().any(|character| character.is_control())
                {
                    return Err(EclatError::Validation(format!("{label} est invalide.")));
                }
            }
        }
        if let Some(version) = &self.seen_changelog_version {
            if version.chars().count() > 32 || version.chars().any(char::is_control) {
                return Err(EclatError::Validation(
                    "La version des nouveautés lues est invalide.".to_string(),
                ));
            }
        }
        if let Some(skin_id) = &self.selected_skin_id {
            if skin_id.is_empty()
                || skin_id.len() > 64
                || !skin_id.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
                })
            {
                return Err(EclatError::Validation(
                    "Le skin sélectionné est invalide.".to_string(),
                ));
            }
        }
        if let Some(id) = &self.active_profile_id {
            crate::paths::validate_id(id)?;
        }
        let username = self.local_username.trim();
        if !(3..=16).contains(&username.chars().count())
            || !username
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            return Err(EclatError::Validation(
                "Le pseudo par défaut doit contenir 3 à 16 lettres, chiffres ou tirets bas."
                    .to_string(),
            ));
        }
        Ok(())
    }
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}

pub struct SettingsStore<'a> {
    db: &'a Database,
}

impl<'a> SettingsStore<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn load(&self) -> Result<Settings, EclatError> {
        let connection = self.db.connect()?;
        let raw: Option<String> = connection
            .query_row("SELECT data FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;

        match raw {
            Some(json) => {
                // Les réglages enregistrés par une version antérieure n'ont pas
                // le champ d'accueil : l'utilisateur a déjà choisi son pseudo,
                // on ne lui redemande pas au premier démarrage après mise à jour.
                let mut value: serde_json::Value = serde_json::from_str(&json)?;
                let mut migrated = false;
                if let Some(object) = value.as_object_mut() {
                    if !object.contains_key("onboardingCompleted") {
                        object.insert(
                            "onboardingCompleted".to_string(),
                            serde_json::Value::Bool(true),
                        );
                        migrated = true;
                    }
                }
                let settings: Settings = serde_json::from_value(value)?;
                settings.validate()?;
                if migrated {
                    self.save(&settings)?;
                }
                Ok(settings)
            }
            None => {
                let settings = Settings::default();
                self.save(&settings)?;
                Ok(settings)
            }
        }
    }

    pub fn save(&self, settings: &Settings) -> Result<(), EclatError> {
        settings.validate()?;
        let json = serde_json::to_string(settings)?;
        let connection = self.db.connect()?;
        connection.execute(
            "INSERT INTO settings (id, data) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET data = excluded.data",
            params![json],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_roundtrip() {
        let directory = tempfile::tempdir().expect("temp dir");
        let db = Database::open(directory.path().join("eclat.db")).expect("open db");
        let store = SettingsStore::new(&db);

        let defaults = store.load().expect("load defaults");
        assert_eq!(defaults, Settings::default());
        assert_eq!(defaults.theme, Theme::Dark);
        assert_eq!(defaults.accent, "#f5a524");
        assert_eq!(defaults.local_username, "Joueur");
        assert!(!defaults.onboarding_completed);
        assert!(!defaults.telemetry);
        assert!(!defaults.close_launcher_on_game_start);
        assert!(defaults.auto_backup_enabled);
        assert_eq!(defaults.selected_skin_id, None);
        assert_eq!(defaults.seen_changelog_version, None);

        let mut changed = defaults.clone();
        changed.theme = Theme::Light;
        changed.accent = "#22d3ee".to_string();
        changed.animations = false;
        changed.sounds = false;
        changed.selected_skin_id = Some("citadin".to_string());
        store.save(&changed).expect("save");

        let reloaded = store.load().expect("reload");
        assert_eq!(reloaded, changed);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let settings: Settings =
            serde_json::from_str(r##"{"theme":"light","accent":"#ffffff"}"##).expect("parse");
        assert_eq!(settings.theme, Theme::Light);
        assert_eq!(settings.language, "fr");
        assert_eq!(settings.default_ram_mb, 4096);
        assert!(settings.sounds);
        assert!(settings.badges_enabled);
        assert!(!settings.onboarding_completed);
        assert!(!settings.close_launcher_on_game_start);
        assert!(settings.auto_backup_enabled);
        assert_eq!(settings.selected_skin_id, None);
        assert_eq!(settings.seen_changelog_version, None);
    }

    #[test]
    fn validates_selected_skin_id() {
        let mut settings = Settings::default();
        settings.selected_skin_id = Some("citadin".to_string());
        assert!(settings.validate().is_ok());
        settings.selected_skin_id = Some("robot-de-neige".to_string());
        assert!(settings.validate().is_ok());
        for invalid in ["", "Citadin", "skin avec espace", "a/b", "../secret"] {
            settings.selected_skin_id = Some(invalid.to_string());
            assert!(settings.validate().is_err(), "{invalid}");
        }
        settings.selected_skin_id = Some("a".repeat(65));
        assert!(settings.validate().is_err());
    }

    #[test]
    fn existing_settings_without_onboarding_are_migrated() {
        let directory = tempfile::tempdir().expect("temp dir");
        let db = Database::open(directory.path().join("eclat.db")).expect("open db");
        db.connect()
            .expect("connect")
            .execute(
                "INSERT INTO settings (id, data) VALUES (1, ?1)",
                params![r##"{"theme":"light","accent":"#ffffff","localUsername":"Rudy"}"##],
            )
            .expect("insert old settings");
        let store = SettingsStore::new(&db);

        let loaded = store.load().expect("load migrated settings");
        assert!(loaded.onboarding_completed);
        assert_eq!(loaded.local_username, "Rudy");

        let raw: String = db
            .connect()
            .expect("connect")
            .query_row("SELECT data FROM settings WHERE id = 1", [], |row| row.get(0))
            .expect("read saved settings");
        assert!(raw.contains("onboardingCompleted"));
    }

    #[test]
    fn rejects_invalid_values() {
        let mut settings = Settings::default();
        settings.accent = "orange".to_string();
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.default_ram_mb = 128;
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.max_concurrent_downloads = 0;
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.language = "de".to_string();
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.local_username = "a b".to_string();
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.active_profile_id = Some("../evil".to_string());
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.java_path = Some("C:\\Java\\java.exe\n".to_string());
        assert!(settings.validate().is_err());

        settings = Settings::default();
        settings.seen_changelog_version = Some("0.9.0".to_string());
        assert!(settings.validate().is_ok());
        settings.seen_changelog_version = Some("0.9.0\n".to_string());
        assert!(settings.validate().is_err());
        settings.seen_changelog_version = Some("x".repeat(33));
        assert!(settings.validate().is_err());
    }
}
