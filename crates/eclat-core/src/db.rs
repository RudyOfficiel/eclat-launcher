use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::Connection;

use crate::error::EclatError;

pub const SCHEMA_VERSION: i64 = 5;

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

        if version < 3 {
            connection.execute_batch(
                r#"
                BEGIN;
                ALTER TABLE profiles ADD COLUMN player_name TEXT;
                PRAGMA user_version = 3;
                COMMIT;
                "#,
            )?;
        }

        if version < 4 {
            connection.execute_batch(
                r#"
                BEGIN;
                CREATE TABLE IF NOT EXISTS play_sessions (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    profile_id TEXT NOT NULL,
                    version_id TEXT NOT NULL,
                    loader TEXT NOT NULL,
                    started_at TEXT NOT NULL,
                    ended_at TEXT,
                    duration_seconds INTEGER NOT NULL DEFAULT 0,
                    ok INTEGER NOT NULL DEFAULT 0,
                    FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
                );
                CREATE INDEX IF NOT EXISTS idx_play_sessions_profile_started
                    ON play_sessions(profile_id, started_at DESC);
                CREATE TABLE IF NOT EXISTS unlocked_badges (
                    profile_id TEXT NOT NULL,
                    badge_id TEXT NOT NULL,
                    unlocked_at TEXT NOT NULL,
                    PRIMARY KEY (profile_id, badge_id),
                    FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
                );
                PRAGMA user_version = 4;
                COMMIT;
                "#,
            )?;
        }

        if version < 5 {
            connection.execute_batch(
                r#"
                BEGIN;
                ALTER TABLE play_sessions ADD COLUMN pid INTEGER;
                ALTER TABLE play_sessions ADD COLUMN last_seen_at TEXT;
                CREATE TABLE IF NOT EXISTS server_playtime (
                    profile_id TEXT NOT NULL,
                    address TEXT NOT NULL,
                    name TEXT,
                    seconds INTEGER NOT NULL DEFAULT 0,
                    last_played_at TEXT,
                    PRIMARY KEY (profile_id, address),
                    FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
                );
                CREATE TABLE IF NOT EXISTS server_favorites (
                    profile_id TEXT NOT NULL,
                    address TEXT NOT NULL,
                    name TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    PRIMARY KEY (profile_id, address),
                    FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
                );
                PRAGMA user_version = 5;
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

        let mut statement = connection
            .prepare("PRAGMA table_info(profiles)")
            .expect("table info");
        let columns: Vec<String> = statement
            .query_map([], |row| row.get::<_, String>(1))
            .expect("columns")
            .filter_map(Result::ok)
            .collect();
        assert!(columns.iter().any(|column| column == "player_name"));

        let mut session_statement = connection
            .prepare("PRAGMA table_info(play_sessions)")
            .expect("table info");
        let session_columns: Vec<String> = session_statement
            .query_map([], |row| row.get::<_, String>(1))
            .expect("columns")
            .filter_map(Result::ok)
            .collect();
        assert!(session_columns.iter().any(|column| column == "pid"));
        assert!(session_columns.iter().any(|column| column == "last_seen_at"));

        for table in [
            "play_sessions",
            "unlocked_badges",
            "server_playtime",
            "server_favorites",
        ] {
            let count: i64 = connection
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    [table],
                    |row| row.get(0),
                )
                .expect("stats table");
            assert_eq!(count, 1, "table {table}");
        }
    }

    #[test]
    fn migrates_a_version_two_database_without_losing_profiles() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("eclat.db");
        {
            let connection = Connection::open(&path).expect("open old db");
            connection
                .execute_batch(
                    r#"
                    CREATE TABLE settings (
                        id INTEGER PRIMARY KEY CHECK (id = 1),
                        data TEXT NOT NULL
                    );
                    CREATE TABLE profiles (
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
                    CREATE TABLE versions (
                        id TEXT PRIMARY KEY NOT NULL,
                        version_type TEXT NOT NULL,
                        java_component TEXT,
                        java_major INTEGER,
                        installed_at TEXT NOT NULL,
                        last_verified_at TEXT
                    );
                    INSERT INTO profiles
                        (id, name, description, mc_version, loader, ram_mb, game_dir, created_at, updated_at)
                    VALUES
                        ('00000000-0000-4000-8000-000000000001', 'Mon profil', '', '26.4', 'vanilla', 4096, 'instances/00000000-0000-4000-8000-000000000001', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
                    PRAGMA user_version = 2;
                    "#,
                )
                .expect("old schema");
        }

        let db = Database::open(&path).expect("migrate");
        let connection = db.connect().expect("connect");
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("schema version");
        assert_eq!(version, SCHEMA_VERSION);
        let (name, player_name): (String, Option<String>) = connection
            .query_row(
                "SELECT name, player_name FROM profiles WHERE id = ?1",
                ["00000000-0000-4000-8000-000000000001"],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("profile kept");
        assert_eq!(name, "Mon profil");
        assert_eq!(player_name, None);
    }

    #[test]
    fn migrates_a_version_four_database_with_open_sessions() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("eclat.db");
        {
            let connection = Connection::open(&path).expect("open old db");
            connection
                .execute_batch(
                    r#"
                    CREATE TABLE settings (
                        id INTEGER PRIMARY KEY CHECK (id = 1),
                        data TEXT NOT NULL
                    );
                    CREATE TABLE profiles (
                        id TEXT PRIMARY KEY NOT NULL,
                        name TEXT NOT NULL,
                        player_name TEXT,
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
                    CREATE TABLE versions (
                        id TEXT PRIMARY KEY NOT NULL,
                        version_type TEXT NOT NULL,
                        java_component TEXT,
                        java_major INTEGER,
                        installed_at TEXT NOT NULL,
                        last_verified_at TEXT
                    );
                    CREATE TABLE play_sessions (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        profile_id TEXT NOT NULL,
                        version_id TEXT NOT NULL,
                        loader TEXT NOT NULL,
                        started_at TEXT NOT NULL,
                        ended_at TEXT,
                        duration_seconds INTEGER NOT NULL DEFAULT 0,
                        ok INTEGER NOT NULL DEFAULT 0,
                        FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
                    );
                    CREATE TABLE unlocked_badges (
                        profile_id TEXT NOT NULL,
                        badge_id TEXT NOT NULL,
                        unlocked_at TEXT NOT NULL,
                        PRIMARY KEY (profile_id, badge_id),
                        FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
                    );
                    INSERT INTO profiles
                        (id, name, description, mc_version, loader, ram_mb, game_dir, created_at, updated_at)
                    VALUES
                        ('00000000-0000-4000-8000-000000000001', 'Mon profil', '', '26.4', 'vanilla', 4096, 'instances/00000000-0000-4000-8000-000000000001', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
                    INSERT INTO play_sessions (profile_id, version_id, loader, started_at)
                    VALUES ('00000000-0000-4000-8000-000000000001', '26.4', 'vanilla', '2026-01-01T00:00:00Z');
                    PRAGMA user_version = 4;
                    "#,
                )
                .expect("old schema");
        }

        let db = Database::open(&path).expect("migrate");
        let connection = db.connect().expect("connect");
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("schema version");
        assert_eq!(version, SCHEMA_VERSION);
        let (pid, last_seen): (Option<i64>, Option<String>) = connection
            .query_row(
                "SELECT pid, last_seen_at FROM play_sessions LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("session kept");
        assert_eq!(pid, None);
        assert_eq!(last_seen, None);
        for table in ["server_playtime", "server_favorites"] {
            let count: i64 = connection
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    [table],
                    |row| row.get(0),
                )
                .expect("server table");
            assert_eq!(count, 1, "table {table}");
        }
    }

    #[test]
    fn rejects_empty_path() {
        assert!(Database::open("").is_err());
    }
}
