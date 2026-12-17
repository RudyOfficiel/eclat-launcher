//! Galerie de skins locaux intégrés.
//!
//! La galerie contient 30 skins originaux du projet et 70 skins réels de
//! créateurs YouTube (Youtubers Ingame, licence MIT ; Youtubers+ Mod, licence
//! zlib). Tous sont des PNG 64x64 livrés avec le launcher : le joueur choisit
//! un modèle dans la galerie et aucun fichier n'est importé. Au lancement, le
//! launcher transmet le PNG choisi et l'agent Java `OfflineSkinInjector`
//! (ressource séparée, licence GPL-3.0) qui applique le skin au joueur local.
//! Les autres joueurs ne le voient pas.
//!
//! Les crédits et licences de chaque skin sont dans `CREDITS.md` et
//! `THIRD_PARTY_NOTICES.md`.

mod generated;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Nom de fichier de l'agent Java, copié dans le dossier d'exécution des skins.
pub const AGENT_JAR_NAME: &str = "offlineskininjector-0.1.2.jar";
/// Emplacement de l'agent dans les ressources Tauri (`BaseDirectory::Resource`).
pub const AGENT_RESOURCE_PATH: &str = "offline-skin/offlineskininjector-0.1.2.jar";
/// Sous-dossier de `%APPDATA%\EclatLauncher` qui reçoit les fichiers de lancement.
pub const RUNTIME_DIR_NAME: &str = "skins";
/// Nombre de skins de la galerie intégrée (30 originaux + 70 créateurs).
pub const SKIN_COUNT: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinInfo {
    pub id: String,
    pub name_fr: String,
    pub name_en: String,
    pub category: String,
    pub desc_fr: String,
    pub desc_en: String,
    pub credit: String,
    pub license: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedSkin {
    pub agent_jar: PathBuf,
    pub skin_png: PathBuf,
}

static CATALOG: OnceLock<Vec<SkinInfo>> = OnceLock::new();

fn entries() -> &'static [SkinInfo] {
    CATALOG.get_or_init(|| {
        serde_json::from_str(generated::SKINS_JSON)
            .expect("le catalogue de skins intégrés doit être un JSON valide")
    })
}

/// Catalogue complet, dans l'ordre de la galerie.
pub fn catalog() -> &'static [SkinInfo] {
    entries()
}

/// Retrouve un skin par son identifiant.
pub fn find(id: &str) -> Option<&'static SkinInfo> {
    entries().iter().find(|skin| skin.id == id)
}

/// Vrai si l'identifiant correspond à un skin intégré et à son PNG.
pub fn is_valid_id(id: &str) -> bool {
    find(id).is_some() && generated::png(id).is_some()
}

/// Octets PNG d'un skin intégré.
pub fn png(id: &str) -> Option<&'static [u8]> {
    generated::png(id)
}

/// Prépare les fichiers transmis au jeu : copie l'agent Java depuis les
/// ressources et écrit le PNG du skin sélectionné dans `runtime_dir`. Les
/// fichiers ne sont réécrits que si leur contenu diffère.
pub fn prepare_runtime(
    runtime_dir: &Path,
    skin_id: &str,
    agent_source: &Path,
) -> Result<PreparedSkin, String> {
    let skin_png_bytes = generated::png(skin_id)
        .ok_or_else(|| "Le skin sélectionné est introuvable.".to_string())?;
    if !agent_source.is_file() {
        return Err(
            "Le fichier d'application des skins est absent. Réinstalle le launcher.".to_string(),
        );
    }
    let agent_bytes = fs::read(agent_source).map_err(|_| {
        "Le fichier d'application des skins est illisible. Réinstalle le launcher.".to_string()
    })?;
    if !agent_bytes.starts_with(b"PK\x03\x04") {
        return Err(
            "Le fichier d'application des skins est invalide. Réinstalle le launcher.".to_string(),
        );
    }
    fs::create_dir_all(runtime_dir)
        .map_err(|error| format!("Impossible de préparer le skin : {error}"))?;
    let agent_jar = runtime_dir.join(AGENT_JAR_NAME);
    write_if_changed(&agent_jar, &agent_bytes)
        .map_err(|error| format!("Impossible de préparer le skin : {error}"))?;
    let skin_png = runtime_dir.join(format!("{skin_id}.png"));
    write_if_changed(&skin_png, skin_png_bytes)
        .map_err(|error| format!("Impossible de préparer le skin : {error}"))?;
    Ok(PreparedSkin {
        agent_jar,
        skin_png,
    })
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Ok(existing) = fs::read(path) {
        if existing == bytes {
            return Ok(());
        }
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, bytes)?;
    if let Err(first_error) = fs::rename(&temp, path) {
        // Windows refuse parfois de remplacer un fichier existant ou verrouillé.
        if path.exists() {
            fs::remove_file(path)?;
            if fs::rename(&temp, path).is_ok() {
                return Ok(());
            }
        }
        let _ = fs::remove_file(&temp);
        return Err(first_error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn be_u32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_be_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    }

    #[test]
    fn catalog_has_hundred_complete_and_unique_skins() {
        let list = catalog();
        assert_eq!(list.len(), SKIN_COUNT);
        assert_eq!(SKIN_COUNT, 100);
        let mut ids = std::collections::HashSet::new();
        let categories = [
            "classic",
            "adventure",
            "fantasy",
            "winter",
            "neon",
            "mystery",
            "creators",
        ];
        let mut creators = 0;
        for skin in list {
            assert!(
                ids.insert(skin.id.as_str()),
                "identifiant en double : {}",
                skin.id
            );
            assert!(
                !skin.id.is_empty()
                    && skin.id.chars().all(|character| {
                        character.is_ascii_lowercase()
                            || character.is_ascii_digit()
                            || character == '-'
                    }),
                "identifiant invalide : {}",
                skin.id
            );
            assert!(categories.contains(&skin.category.as_str()), "{}", skin.id);
            for value in [
                &skin.name_fr,
                &skin.name_en,
                &skin.desc_fr,
                &skin.desc_en,
                &skin.credit,
                &skin.license,
            ] {
                assert!(!value.trim().is_empty(), "métadonnée vide pour {}", skin.id);
            }
            if skin.category == "creators" {
                creators += 1;
            }
            assert!(find(&skin.id).is_some());
            assert!(is_valid_id(&skin.id));
        }
        assert_eq!(creators, 70);
        assert_eq!(list.len() - creators, 30);
        let dream = find("dream").expect("skin Dream");
        assert_eq!(dream.credit, "Janne_MC");
        assert_eq!(dream.license, "MIT");
        let technoblade = find("technoblade").expect("skin Technoblade");
        assert_eq!(technoblade.credit, "Janne_MC");
        let captain = find("captainsparklez").expect("skin CaptainSparklez");
        assert_eq!(captain.credit, "supercat765");
        assert_eq!(captain.license, "Zlib");
        let original = find("citadin").expect("skin original");
        assert_eq!(original.credit, "Éclat Launcher");
        assert_eq!(original.license, "MIT");
        assert!(!is_valid_id("skin-inconnu"));
        assert!(!is_valid_id(""));
        assert!(find("skin-inconnu").is_none());
        assert!(png("skin-inconnu").is_none());
    }

    #[test]
    fn every_skin_is_a_valid_64x64_rgba_png() {
        let signature = b"\x89PNG\r\n\x1a\n";
        for skin in catalog() {
            let bytes = png(&skin.id).expect("png présent");
            assert!(bytes.len() > 200, "{}", skin.id);
            assert_eq!(&bytes[..8], signature, "{}", skin.id);
            assert_eq!(&bytes[12..16], b"IHDR", "{}", skin.id);
            assert_eq!(be_u32(bytes, 16), 64, "largeur de {}", skin.id);
            assert_eq!(be_u32(bytes, 20), 64, "hauteur de {}", skin.id);
            assert_eq!(bytes[24], 8, "profondeur de {}", skin.id);
            assert_eq!(bytes[25], 6, "type couleur RGBA de {}", skin.id);
            assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
        }
    }

    #[test]
    fn prepares_agent_and_skin_once_then_updates_changed_files() {
        let directory = tempfile::tempdir().expect("dossier temporaire");
        let runtime = directory.path().join("skins");
        let source = directory.path().join("agent.jar");
        fs::write(&source, b"PK\x03\x04agent-v1").expect("agent source");

        let first = prepare_runtime(&runtime, "citadin", &source).expect("préparation");
        assert_eq!(first.agent_jar, runtime.join(AGENT_JAR_NAME));
        assert_eq!(first.skin_png, runtime.join("citadin.png"));
        assert_eq!(
            fs::read(&first.agent_jar).expect("agent"),
            b"PK\x03\x04agent-v1"
        );
        assert_eq!(
            fs::read(&first.skin_png).expect("skin"),
            png("citadin").expect("png")
        );

        fs::write(&source, b"PK\x03\x04agent-v2").expect("agent mis à jour");
        let second = prepare_runtime(&runtime, "citadin", &source).expect("mise à jour");
        assert_eq!(second, first);
        assert_eq!(
            fs::read(&second.agent_jar).expect("agent"),
            b"PK\x03\x04agent-v2"
        );
        assert!(!runtime.join(format!("{}.tmp", "citadin")).exists());

        let other = prepare_runtime(&runtime, "robot", &source).expect("autre skin");
        assert!(other.skin_png.ends_with("robot.png"));
        assert!(runtime.join("citadin.png").exists());
    }

    #[test]
    fn rejects_unknown_skin_and_invalid_agent() {
        let directory = tempfile::tempdir().expect("dossier temporaire");
        let runtime = directory.path().join("skins");
        let source = directory.path().join("agent.jar");
        fs::write(&source, b"PK\x03\x04agent").expect("agent source");

        let unknown = prepare_runtime(&runtime, "inconnu", &source).expect_err("skin inconnu");
        assert_eq!(unknown, "Le skin sélectionné est introuvable.");

        let missing = directory.path().join("absent.jar");
        let error = prepare_runtime(&runtime, "citadin", &missing).expect_err("agent absent");
        assert!(error.contains("absent"));

        fs::write(&source, b"not a jar").expect("faux agent");
        let invalid = prepare_runtime(&runtime, "citadin", &source).expect_err("agent invalide");
        assert!(invalid.contains("invalide"));
        assert!(!runtime.join(AGENT_JAR_NAME).exists());
    }
}
