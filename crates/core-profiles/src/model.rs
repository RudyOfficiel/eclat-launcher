use eclat_core::{
    error::EclatError,
    paths::{validate_file_component, validate_id},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    #[default]
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
    Quilt,
}

impl LoaderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Fabric => "fabric",
            Self::Forge => "forge",
            Self::NeoForge => "neoforge",
            Self::Quilt => "quilt",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "vanilla" => Some(Self::Vanilla),
            "fabric" => Some(Self::Fabric),
            "forge" => Some(Self::Forge),
            "neoforge" => Some(Self::NeoForge),
            "quilt" => Some(Self::Quilt),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub player_name: Option<String>,
    pub description: String,
    pub mc_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub ram_mb: u32,
    pub game_dir: String,
    pub icon: Option<String>,
    pub cover: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub last_played_at: Option<String>,
}

impl Profile {
    pub fn validate(&self) -> Result<(), EclatError> {
        validate_id(&self.id)?;
        NewProfile {
            name: self.name.clone(),
            player_name: self.player_name.clone(),
            description: Some(self.description.clone()),
            mc_version: self.mc_version.clone(),
            loader: self.loader,
            loader_version: self.loader_version.clone(),
            ram_mb: self.ram_mb,
        }
        .validate()?;
        if self.game_dir.trim().is_empty() || self.game_dir.chars().count() > 512 {
            return Err(EclatError::Validation(
                "Le dossier de jeu du profil est invalide.".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProfile {
    pub name: String,
    #[serde(default)]
    pub player_name: Option<String>,
    pub description: Option<String>,
    pub mc_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub ram_mb: u32,
}

impl NewProfile {
    pub fn validate(&self) -> Result<(), EclatError> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(EclatError::Validation(
                "Le nom du profil est obligatoire.".to_string(),
            ));
        }
        if name.chars().count() > 64 {
            return Err(EclatError::Validation(
                "Le nom du profil ne doit pas dépasser 64 caractères.".to_string(),
            ));
        }
        if let Some(player_name) = &self.player_name {
            validate_player_name(player_name)?;
        }
        if self.mc_version.trim().is_empty() {
            return Err(EclatError::Validation(
                "La version Minecraft est obligatoire.".to_string(),
            ));
        }
        validate_file_component(self.mc_version.trim())?;
        if !(1024..=65536).contains(&self.ram_mb) {
            return Err(EclatError::Validation(
                "La RAM du profil doit être comprise entre 1024 et 65536 Mo.".to_string(),
            ));
        }
        if let Some(description) = &self.description {
            if description.chars().count() > 500 {
                return Err(EclatError::Validation(
                    "La description du profil ne doit pas dépasser 500 caractères.".to_string(),
                ));
            }
        }
        if let Some(version) = &self.loader_version {
            if version.chars().count() > 64 {
                return Err(EclatError::Validation(
                    "La version du loader est trop longue.".to_string(),
                ));
            }
        }
        Ok(())
    }
}

/// Pseudo affiché dans Minecraft en mode local : mêmes règles que le pseudo
/// hors ligne de Minecraft (3 à 16 lettres, chiffres ou tirets bas).
pub fn validate_player_name(value: &str) -> Result<String, EclatError> {
    let name = value.trim();
    if !(3..=16).contains(&name.chars().count())
        || !name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        return Err(EclatError::Validation(
            "Le pseudo en jeu doit contenir 3 à 16 lettres, chiffres ou tirets bas.".to_string(),
        ));
    }
    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_strings_roundtrip() {
        for loader in [
            LoaderKind::Vanilla,
            LoaderKind::Fabric,
            LoaderKind::Forge,
            LoaderKind::NeoForge,
            LoaderKind::Quilt,
        ] {
            assert_eq!(LoaderKind::from_str(loader.as_str()), Some(loader));
        }
        assert_eq!(LoaderKind::from_str("unknown"), None);
    }

    #[test]
    fn rejects_blank_profile_name() {
        let profile = NewProfile {
            name: "   ".to_string(),
            player_name: None,
            description: None,
            mc_version: "26.4".to_string(),
            loader: LoaderKind::Vanilla,
            loader_version: None,
            ram_mb: 4096,
        };
        assert!(profile.validate().is_err());
    }

    #[test]
    fn validates_the_player_name() {
        let mut profile = NewProfile {
            name: "Survie".to_string(),
            player_name: Some("Rudy_26".to_string()),
            description: None,
            mc_version: "26.4".to_string(),
            loader: LoaderKind::Vanilla,
            loader_version: None,
            ram_mb: 4096,
        };
        assert!(profile.validate().is_ok());
        assert_eq!(validate_player_name("  Rudy_26 ").unwrap(), "Rudy_26");
        assert!(validate_player_name("ab").is_err());
        assert!(validate_player_name("nom trop long pour minecraft").is_err());
        assert!(validate_player_name("Rudy!").is_err());

        profile.player_name = Some("a b".to_string());
        assert!(profile.validate().is_err());
    }
}
