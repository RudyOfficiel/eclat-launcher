use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{db::Database, error::EclatError};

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
        connection.execute(
            "UPDATE versions SET last_verified_at = ?2 WHERE id = ?1",
            params![id, now],
        )?;
        Ok(())
    }

    pub fn remove(&self, id: &str) -> Result<(), EclatError> {
        let connection = self.db.connect()?;
        connection.execute("DELETE FROM versions WHERE id = ?1", [id])?;
        Ok(())
    }
}

fn map_version(row: &rusqlite::Row<'_>) -> rusqlite::Result<InstalledVersion> {
    let java_major: Option<i64> = row.get(3)?;
    Ok(InstalledVersion {
        id: row.get(0)?,
        version_type: row.get(1)?,
        java_component: row.get(2)?,
        java_major: java_major.map(|value| value as u32),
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
}
