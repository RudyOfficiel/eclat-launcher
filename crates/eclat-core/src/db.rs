use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::Connection;

use crate::error::EclatError;

pub const SCHEMA_VERSION: i64 = 2;

#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, EclatError> {
        let path = path.into();
        if path.as_os_str().is_empty() {
            return Err(EclatError::Validation(
                "Le chemin de la base de données est vide.".to_string(),
            ));
        }
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let database = Self { path };
        database.migrate()?;
        Ok(database)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn connect(&self) -> Result<Connection, EclatError> {
        let connection = Connection::open(&self.path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        Ok(connection)
    }

    pub fn migrate(&self) -> Result<(), EclatError> {
        let connection = self.connect()?;
        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

        if version > SCHEMA_VERSION {
            return Err(EclatError::Validation(
                "Cette base de données a été créée par une version plus récente du launcher."
                    .to_string(),
            ));
        }

        if version < 1 {
            connection.execute_batch(
                r#"
                BEGIN;
                CREATE TABLE IF NOT EXISTS settings (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    data TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS profiles (
                    id TEXT PRIMARY KEY NOT NULL,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL DEFAULT '',
                    mc_version TEXT NOT NULL,
                    loader TEXT NOT NULL,
                    loader_version TEXT,
                    ram_mb INTEGER NOT NULL,
                    game_dir TEXT NOT NULL,
                    icon TEXT,
                    cover TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    last_played_at TEXT
                );
                CREATE INDEX IF NOT EXISTS idx_profiles_last_played
                    ON profiles(last_played_at DESC);
                PRAGMA user_version = 1;
                COMMIT;
                "#,
            )?;
        }

        if version < 2 {
            connection.execute_batch(
                r#"
                BEGIN;
                CREATE TABLE IF NOT EXISTS versions (
                    id TEXT PRIMARY KEY NOT NULL,
                    version_type TEXT NOT NULL,
                    java_component TEXT,
                    java_major INTEGER,
                    installed_at TEXT NOT NULL,
                    last_verified_at TEXT
                );
                PRAGMA user_version = 2;
                COMMIT;
                "#,
            )?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_creates_and_migrates() {
        let directory = tempfile::tempdir().expect("temp dir");
        let db = Database::open(directory.path().join("eclat.db")).expect("open db");
        let connection = db.connect().expect("connect");

        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("schema version");
        assert_eq!(version, SCHEMA_VERSION);

        let table_count: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'profiles'",
                [],
                |row| row.get(0),
            )
            .expect("profiles table");
        assert_eq!(table_count, 1);

        let versions_table: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'versions'",
                [],
                |row| row.get(0),
            )
            .expect("versions table");
        assert_eq!(versions_table, 1);
    }

    #[test]
    fn rejects_empty_path() {
        assert!(Database::open("").is_err());
    }
}
