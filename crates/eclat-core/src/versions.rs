use std::collections::HashSet;

use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{db::Database, error::EclatError, paths::AppPaths};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledVersion {
    pub id: String,
    pub version_type: String,
    pub java_component: Option<String>,
    pub java_major: Option<u32>,
    pub installed_at: String,
    pub last_verified_at: Option<String>,
}

pub struct VersionStore<'a> {
    db: &'a Database,
}

impl<'a> VersionStore<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn list(&self) -> Result<Vec<InstalledVersion>, EclatError> {
        let connection = self.db.connect()?;
        let mut statement = connection.prepare(
            "SELECT id, version_type, java_component, java_major, installed_at, last_verified_at
             FROM versions ORDER BY installed_at DESC",
        )?;
        let rows = statement.query_map([], map_version)?;
        let mut versions = Vec::new();
        for row in rows {
            versions.push(row?);
        }
        Ok(versions)
    }

    pub fn get(&self, id: &str) -> Result<Option<InstalledVersion>, EclatError> {
        let connection = self.db.connect()?;
        connection
            .query_row(
                "SELECT id, version_type, java_component, java_major, installed_at, last_verified_at
                 FROM versions WHERE id = ?1",
                [id],
                map_version,
            )
            .optional()
            .map_err(EclatError::from)
    }

    pub fn mark_installed(
        &self,
        id: &str,
        version_type: &str,
        java_component: Option<&str>,
        java_major: Option<u32>,
    ) -> Result<InstalledVersion, EclatError> {
        crate::paths::validate_file_component(id)?;
        if version_type.trim().is_empty()
            || version_type.chars().count() > 32
            || version_type.chars().any(|character| character.is_control())
        {
            return Err(EclatError::Validation(
                "Le type de version est invalide.".to_string(),
            ));
        }
        if let Some(component) = java_component {
            crate::paths::validate_file_component(component)?;
        }
        let now = Utc::now().to_rfc3339();
        let connection = self.db.connect()?;
        connection.execute(
            "INSERT INTO versions
             (id, version_type, java_component, java_major, installed_at, last_verified_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(id) DO UPDATE SET
                version_type = excluded.version_type,
                java_component = excluded.java_component,
                java_major = excluded.java_major,
                installed_at = excluded.installed_at,
                last_verified_at = excluded.last_verified_at",
            params![
                id,
                version_type,
                java_component,
                java_major.map(i64::from),
                now
            ],
        )?;
        self.get(id)?.ok_or_else(|| {
            EclatError::Internal("L'installation n'a pas pu être enregistrée.".to_string())
        })
    }

    pub fn touch_verified(&self, id: &str) -> Result<(), EclatError> {
        let now = Utc::now().to_rfc3339();
        let connection = self.db.connect()?;
        let changed = connection.execute(
            "UPDATE versions SET last_verified_at = ?2 WHERE id = ?1",
            params![id, now],
        )?;
        if changed == 0 {
            return Err(EclatError::NotFound(
                "Cette version n'est pas installée.".to_string(),
            ));
        }
        Ok(())
    }

    pub fn remove(&self, id: &str) -> Result<(), EclatError> {
        let connection = self.db.connect()?;
        connection.execute("DELETE FROM versions WHERE id = ?1", [id])?;
        Ok(())
    }
}

/// Supprime les dossiers et les entrées en base des versions candidates, sauf
/// celles encore utilisées par un autre profil (`kept`). Retourne les versions
/// effectivement présentes sur le disque ou en base avant le nettoyage.
pub fn remove_unused_versions(
    paths: &AppPaths,
    db: &Database,
    candidates: &[String],
    kept: &HashSet<String>,
) -> Result<Vec<String>, EclatError> {
    let store = VersionStore::new(db);
    let mut removed = Vec::new();
    let mut seen = HashSet::new();
    for candidate in candidates {
        let version_id = candidate.trim();
        if version_id.is_empty() || kept.contains(version_id) || !seen.insert(version_id) {
            continue;
        }
        let directory = paths.version_dir(version_id)?;
        let was_on_disk = if directory.is_dir() {
            std::fs::remove_dir_all(&directory).map_err(|error| {
                EclatError::Internal(format!(
                    "Le dossier {} n'a pas pu être supprimé : {error}",
                    directory.display()
                ))
            })?;
            true
        } else {
            false
        };
        let was_in_db = store.get(version_id)?.is_some();
        if was_in_db {
            store.remove(version_id)?;
        }
        if was_on_disk || was_in_db {
            removed.push(version_id.to_string());
        }
    }
    Ok(removed)
}

fn map_version(row: &rusqlite::Row<'_>) -> rusqlite::Result<InstalledVersion> {
    let java_major: Option<i64> = row.get(3)?;
    Ok(InstalledVersion {
        id: row.get(0)?,
        version_type: row.get(1)?,
        java_component: row.get(2)?,
        java_major: java_major.and_then(|value| u32::try_from(value).ok()),
        installed_at: row.get(4)?,
        last_verified_at: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_lists_and_removes_versions() {
        let directory = tempfile::tempdir().expect("temp dir");
        let db = Database::open(directory.path().join("eclat.db")).expect("open db");
        let store = VersionStore::new(&db);

        assert!(store.list().expect("empty list").is_empty());

        let installed = store
            .mark_installed("26.4", "release", Some("java-runtime-epsilon"), Some(25))
            .expect("mark installed");
        assert_eq!(installed.id, "26.4");
        assert_eq!(installed.java_major, Some(25));

        let list = store.list().expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].version_type, "release");

        store.touch_verified("26.4").expect("touch");
        assert!(store.get("26.4").expect("get").is_some());

        store.remove("26.4").expect("remove");
        assert!(store.get("26.4").expect("get").is_none());
    }

    #[test]
    fn removes_unused_versions_from_disk_and_db_only() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let db = Database::open(directory.path().join("eclat.db")).expect("open db");
        let store = VersionStore::new(&db);

        for id in ["26.4", "forge-loader-67.0.5-26.4", "26.3"] {
            let version_dir = paths.version_dir(id).expect("version dir");
            std::fs::create_dir_all(version_dir.join("natives")).expect("version files");
            std::fs::write(version_dir.join(format!("{id}.json")), b"{}").expect("json");
            store
                .mark_installed(id, "release", None, None)
                .expect("mark installed");
        }

        let kept: HashSet<String> = ["26.4".to_string()].into_iter().collect();
        let candidates = vec![
            "26.4".to_string(),
            "forge-loader-67.0.5-26.4".to_string(),
            "26.3".to_string(),
            "absent".to_string(),
            " ".to_string(),
        ];
        let removed = remove_unused_versions(&paths, &db, &candidates, &kept).expect("cleanup");
        assert_eq!(removed, vec!["forge-loader-67.0.5-26.4", "26.3"]);

        assert!(paths.version_dir("26.4").expect("dir").is_dir());
        assert!(store.get("26.4").expect("get").is_some());
        assert!(!paths
            .version_dir("forge-loader-67.0.5-26.4")
            .expect("dir")
            .exists());
        assert!(!paths.version_dir("26.3").expect("dir").exists());
        assert!(store
            .get("forge-loader-67.0.5-26.4")
            .expect("get")
            .is_none());
        assert!(store.get("26.3").expect("get").is_none());
    }
}
