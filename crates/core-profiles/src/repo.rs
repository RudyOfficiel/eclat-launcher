use chrono::Utc;
use eclat_core::{db::Database, error::EclatError, paths::validate_id};
use rusqlite::{params, OptionalExtension, Row};
use uuid::Uuid;

use crate::model::{LoaderKind, NewProfile, Profile};

const COLUMNS: &str = "id, name, player_name, description, mc_version, loader, loader_version, ram_mb, game_dir, icon, cover, created_at, updated_at, last_played_at";

pub struct ProfileRepo<'a> {
    db: &'a Database,
}

impl<'a> ProfileRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn list(&self) -> Result<Vec<Profile>, EclatError> {
        let connection = self.db.connect()?;
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM profiles ORDER BY COALESCE(last_played_at, created_at) DESC"
        ))?;
        let rows = statement.query_map([], map_profile)?;
        let mut profiles = Vec::new();
        for row in rows {
            profiles.push(row?);
        }
        Ok(profiles)
    }

    pub fn get(&self, id: &str) -> Result<Profile, EclatError> {
        validate_id(id)?;
        let connection = self.db.connect()?;
        connection
            .query_row(
                &format!("SELECT {COLUMNS} FROM profiles WHERE id = ?1"),
                [id],
                map_profile,
            )
            .optional()?
            .ok_or_else(|| EclatError::NotFound("Ce profil n'existe pas.".to_string()))
    }

    pub fn create(&self, input: NewProfile) -> Result<Profile, EclatError> {
        input.validate()?;
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let name = input.name.trim().to_string();
        let player_name = input
            .player_name
            .as_deref()
            .map(str::trim)
            .map(str::to_string);
        let description = input.description.unwrap_or_default().trim().to_string();
        let game_dir = format!("instances/{id}");
        let connection = self.db.connect()?;
        connection.execute(
            "INSERT INTO profiles
             (id, name, player_name, description, mc_version, loader, loader_version, ram_mb, game_dir,
              icon, cover, created_at, updated_at, last_played_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, NULL, ?10, ?10, NULL)",
            params![
                &id,
                &name,
                player_name,
                &description,
                input.mc_version.trim(),
                input.loader.as_str(),
                input.loader_version,
                input.ram_mb,
                &game_dir,
                &now
            ],
        )?;
        self.get(&id)
    }

    pub fn update(&self, profile: &Profile) -> Result<(), EclatError> {
        profile.validate()?;
        let now = Utc::now().to_rfc3339();
        let connection = self.db.connect()?;
        let player_name = profile
            .player_name
            .as_deref()
            .map(str::trim)
            .map(str::to_string);
        let changed = connection.execute(
            "UPDATE profiles
             SET name = ?2, player_name = ?3, description = ?4, mc_version = ?5, loader = ?6,
                 loader_version = ?7, ram_mb = ?8, game_dir = ?9, icon = ?10,
                 cover = ?11, updated_at = ?12, last_played_at = ?13
             WHERE id = ?1",
            params![
                &profile.id,
                profile.name.trim(),
                player_name,
                profile.description.trim(),
                profile.mc_version.trim(),
                profile.loader.as_str(),
                profile.loader_version,
                profile.ram_mb,
                profile.game_dir.trim(),
                profile.icon,
                profile.cover,
                &now,
                profile.last_played_at
            ],
        )?;
        if changed == 0 {
            return Err(EclatError::NotFound("Ce profil n'existe pas.".to_string()));
        }
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<(), EclatError> {
        validate_id(id)?;
        let connection = self.db.connect()?;
        let changed = connection.execute("DELETE FROM profiles WHERE id = ?1", [id])?;
        if changed == 0 {
            return Err(EclatError::NotFound("Ce profil n'existe pas.".to_string()));
        }
        Ok(())
    }

    pub fn duplicate(&self, id: &str) -> Result<Profile, EclatError> {
        let source = self.get(id)?;
        let used: std::collections::HashSet<String> = self
            .list()?
            .into_iter()
            .map(|profile| profile.name.trim().to_lowercase())
            .collect();
        let original = source.name.trim();
        let mut counter = 1usize;
        let name = loop {
            let suffix = if counter == 1 {
                " (copie)".to_string()
            } else {
                format!(" (copie {counter})")
            };
            let max_base = 64usize.saturating_sub(suffix.chars().count());
            let base: String = original.chars().take(max_base).collect();
            let candidate = format!("{}{suffix}", base.trim_end());
            if !used.contains(&candidate.to_lowercase()) {
                break candidate;
            }
            counter += 1;
        };
        self.create(NewProfile {
            name,
            player_name: source.player_name,
            description: Some(source.description),
            mc_version: source.mc_version,
            loader: source.loader,
            loader_version: source.loader_version,
            ram_mb: source.ram_mb,
        })
    }

    /// Insère un profil complet avec son identifiant et ses dates, pour
    /// l'import d'une archive de sauvegarde. L'identifiant doit être libre.
    pub fn insert_imported(&self, profile: &Profile) -> Result<(), EclatError> {
        profile.validate()?;
        let connection = self.db.connect()?;
        let player_name = profile
            .player_name
            .as_deref()
            .map(str::trim)
            .map(str::to_string);
        connection.execute(
            "INSERT INTO profiles
             (id, name, player_name, description, mc_version, loader, loader_version, ram_mb, game_dir,
              icon, cover, created_at, updated_at, last_played_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                &profile.id,
                profile.name.trim(),
                player_name,
                profile.description.trim(),
                profile.mc_version.trim(),
                profile.loader.as_str(),
                profile.loader_version,
                profile.ram_mb,
                profile.game_dir.trim(),
                profile.icon,
                profile.cover,
                &profile.created_at,
                &profile.updated_at,
                profile.last_played_at
            ],
        )?;
        Ok(())
    }

    pub fn touch_last_played(&self, id: &str) -> Result<(), EclatError> {
        validate_id(id)?;
        let now = Utc::now().to_rfc3339();
        let connection = self.db.connect()?;
        let changed = connection.execute(
            "UPDATE profiles SET last_played_at = ?2, updated_at = ?2 WHERE id = ?1",
            params![id, now],
        )?;
        if changed == 0 {
            return Err(EclatError::NotFound("Ce profil n'existe pas.".to_string()));
        }
        Ok(())
    }

    pub fn ensure_default(&self) -> Result<Profile, EclatError> {
        if let Some(profile) = self.list()?.into_iter().next() {
            return Ok(profile);
        }
        self.create(NewProfile {
            name: "Mon profil".to_string(),
            player_name: None,
            description: Some("Profil Vanilla par défaut".to_string()),
            mc_version: "26.4".to_string(),
            loader: LoaderKind::Vanilla,
            loader_version: None,
            ram_mb: 4096,
        })
    }
}

fn map_profile(row: &Row<'_>) -> rusqlite::Result<Profile> {
    let loader_value: String = row.get(5)?;
    Ok(Profile {
        id: row.get(0)?,
        name: row.get(1)?,
        player_name: row.get(2)?,
        description: row.get(3)?,
        mc_version: row.get(4)?,
        loader: LoaderKind::from_str(&loader_value).unwrap_or_default(),
        loader_version: row.get(6)?,
        ram_mb: row.get(7)?,
        game_dir: row.get(8)?,
        icon: row.get(9)?,
        cover: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
        last_played_at: row.get(13)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (TempDir, Database) {
        let directory = tempfile::tempdir().expect("temp dir");
        let db = Database::open(directory.path().join("eclat.db")).expect("open db");
        (directory, db)
    }

    #[test]
    fn creates_and_lists_a_default_profile() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);

        let profile = repo.ensure_default().expect("default profile");
        assert_eq!(profile.name, "Mon profil");
        assert_eq!(profile.loader, LoaderKind::Vanilla);
        assert!(profile.game_dir.starts_with("instances/"));

        let profiles = repo.list().expect("list");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].id, profile.id);
    }

    #[test]
    fn ensures_default_is_idempotent() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);
        let first = repo.ensure_default().expect("first");
        let second = repo.ensure_default().expect("second");
        assert_eq!(first.id, second.id);
        assert_eq!(repo.list().expect("list").len(), 1);
    }

    #[test]
    fn updates_and_deletes_a_profile() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);
        let mut profile = repo.ensure_default().expect("default");

        profile.name = "Fabric survie".to_string();
        profile.loader = LoaderKind::Fabric;
        profile.loader_version = Some("0.20.1".to_string());
        profile.ram_mb = 6144;
        repo.update(&profile).expect("update");

        let reloaded = repo.get(&profile.id).expect("get");
        assert_eq!(reloaded.name, "Fabric survie");
        assert_eq!(reloaded.loader, LoaderKind::Fabric);
        assert_eq!(reloaded.ram_mb, 6144);

        repo.delete(&profile.id).expect("delete");
        assert!(repo.get(&profile.id).is_err());
    }

    #[test]
    fn duplicates_and_touches_a_profile() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);
        let source = repo.ensure_default().expect("default");

        let copy = repo.duplicate(&source.id).expect("duplicate");
        assert_ne!(copy.id, source.id);
        assert!(copy.name.ends_with("(copie)"));
        assert_eq!(copy.mc_version, source.mc_version);
        assert!(copy.game_dir.starts_with("instances/"));

        repo.touch_last_played(&copy.id).expect("touch");
        let reloaded = repo.get(&copy.id).expect("get");
        assert!(reloaded.last_played_at.is_some());
    }

    #[test]
    fn duplicate_of_a_long_name_gets_a_unique_valid_name() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);
        let long_name = "a".repeat(64);
        let source = repo
            .create(NewProfile {
                name: long_name.clone(),
                player_name: None,
                description: None,
                mc_version: "26.4".to_string(),
                loader: LoaderKind::Vanilla,
                loader_version: None,
                ram_mb: 4096,
            })
            .expect("create");
        let first = repo.duplicate(&source.id).expect("first copy");
        let second = repo.duplicate(&source.id).expect("second copy");
        assert!(first.name.chars().count() <= 64);
        assert!(second.name.chars().count() <= 64);
        assert_ne!(first.name, source.name);
        assert_ne!(first.name, second.name);
    }

    #[test]
    fn rejects_invalid_profiles() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);
        let result = repo.create(NewProfile {
            name: "".to_string(),
            player_name: None,
            description: None,
            mc_version: "26.4".to_string(),
            loader: LoaderKind::Vanilla,
            loader_version: None,
            ram_mb: 4096,
        });
        assert!(result.is_err());
    }

    #[test]
    fn stores_and_updates_the_player_name() {
        let (_directory, db) = setup();
        let repo = ProfileRepo::new(&db);
        let mut profile = repo
            .create(NewProfile {
                name: "Survie".to_string(),
                player_name: Some("Rudy_26".to_string()),
                description: None,
                mc_version: "26.4".to_string(),
                loader: LoaderKind::Vanilla,
                loader_version: None,
                ram_mb: 4096,
            })
            .expect("create");
        assert_eq!(profile.player_name.as_deref(), Some("Rudy_26"));

        profile.player_name = Some("AutreNom".to_string());
        repo.update(&profile).expect("update");
        let reloaded = repo.get(&profile.id).expect("get");
        assert_eq!(reloaded.player_name.as_deref(), Some("AutreNom"));

        let copy = repo.duplicate(&profile.id).expect("duplicate");
        assert_eq!(copy.player_name.as_deref(), Some("AutreNom"));

        let invalid = repo.create(NewProfile {
            name: "Invalide".to_string(),
            player_name: Some("x".to_string()),
            description: None,
            mc_version: "26.4".to_string(),
            loader: LoaderKind::Vanilla,
            loader_version: None,
            ram_mb: 4096,
        });
        assert!(invalid.is_err());
    }
}
