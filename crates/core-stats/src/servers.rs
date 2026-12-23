//! Serveurs favoris et temps de jeu par serveur.
//!
//! Le temps de jeu est extrait du journal Minecraft de l'instance
//! (`<instance>/logs/latest.log`) : le client y écrit toujours, même après la
//! fermeture du launcher. Les lignes de connexion ressemblent à
//! `[12:34:56] [Render thread/INFO]: Connecting to play.example.com, 25565`.

use std::collections::HashMap;
use std::path::Path;

use chrono::{DateTime, Local, NaiveDate, NaiveTime, TimeZone, Utc};
use core_profiles::repo::ProfileRepo;
use eclat_core::{db::Database, error::EclatError};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::servers_dat::{
    DEFAULT_SERVER_ADDRESS, DEFAULT_SERVER_ICON_BASE64, DEFAULT_SERVER_NAME,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    pub address: String,
    pub name: String,
    pub favorite: bool,
    /// Serveur officiel Astralith, toujours listé en premier.
    pub default_server: bool,
    pub playtime_seconds: u64,
    pub last_played_at: Option<String>,
    pub created_at: Option<String>,
    /// Icône du serveur officiel, prête à afficher dans l'interface.
    pub icon_data_url: Option<String>,
}

fn is_default_server(address: &str) -> bool {
    address == DEFAULT_SERVER_ADDRESS
}

fn default_server_icon_data_url() -> Option<String> {
    Some(format!("data:image/png;base64,{DEFAULT_SERVER_ICON_BASE64}"))
}

fn default_server_info() -> ServerInfo {
    ServerInfo {
        address: DEFAULT_SERVER_ADDRESS.to_string(),
        name: DEFAULT_SERVER_NAME.to_string(),
        favorite: false,
        default_server: true,
        playtime_seconds: 0,
        last_played_at: None,
        created_at: None,
        icon_data_url: default_server_icon_data_url(),
    }
}

/// Normalise une adresse de serveur en `hote` ou `hote:port`.
/// Le port 25565 (port Minecraft par défaut) est retiré. Les schémas, chemins
/// et espaces sont refusés : seuls un nom d'hôte, une IPv4 ou un port valide
/// sont acceptés.
pub fn normalize_server_address(input: &str) -> Result<String, EclatError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(EclatError::Validation(
            "L'adresse du serveur est obligatoire.".to_string(),
        ));
    }
    if trimmed.len() > 260
        || trimmed.chars().any(|character| {
            character.is_whitespace() || character.is_control() || !character.is_ascii()
        })
    {
        return Err(invalid_address());
    }
    if trimmed.contains("://")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('@')
        || trimmed.contains('?')
        || trimmed.contains('#')
    {
        return Err(invalid_address());
    }
    let (host, port) = if let Some(index) = trimmed.rfind(':') {
        let (host, port) = trimmed.split_at(index);
        let port_text = &port[1..];
        if host.contains(':') || port_text.is_empty() {
            return Err(invalid_address());
        }
        let port: u16 = port_text.parse().map_err(|_| invalid_address())?;
        if port == 0 {
            return Err(invalid_address());
        }
        (host, Some(port))
    } else {
        (trimmed, None)
    };
    if host.is_empty()
        || host.len() > 253
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
    {
        return Err(invalid_address());
    }
    if !host
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_'))
        || !host.chars().any(|character| character.is_ascii_alphanumeric())
        || host.starts_with('-')
        || host.ends_with('-')
        || host.starts_with('_')
        || host.ends_with('_')
    {
        return Err(invalid_address());
    }
    let host = host.to_ascii_lowercase();
    match port {
        Some(port) if port != 25565 => Ok(format!("{host}:{port}")),
        _ => Ok(host),
    }
}

fn invalid_address() -> EclatError {
    EclatError::Validation(
        "L'adresse du serveur est invalide. Utilise un nom d'hôte ou une adresse IP, avec un port entre 1 et 65535 si besoin.".to_string(),
    )
}

fn validate_server_name(name: &str) -> Result<String, EclatError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(EclatError::Validation(
            "Le nom du serveur est obligatoire.".to_string(),
        ));
    }
    if trimmed.chars().count() > 32 {
        return Err(EclatError::Validation(
            "Le nom du serveur ne doit pas dépasser 32 caractères.".to_string(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(EclatError::Validation(
            "Le nom du serveur contient des caractères interdits.".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Liste les serveurs connus d'un profil : le serveur officiel Astralith,
/// puis les favoris et les serveurs déjà visités. Le serveur officiel vient
/// toujours en premier, puis les favoris, puis les serveurs triés par dernière
/// connexion décroissante.
pub fn list_servers(db: &Database, profile_id: &str) -> Result<Vec<ServerInfo>, EclatError> {
    ProfileRepo::new(db).get(profile_id)?;
    let connection = db.connect()?;

    let mut favorites: HashMap<String, (String, String)> = HashMap::new();
    {
        let mut statement = connection.prepare(
            "SELECT address, name, created_at FROM server_favorites WHERE profile_id = ?1",
        )?;
        let rows = statement.query_map([profile_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (address, name, created_at) = row?;
            favorites.insert(address, (name, created_at));
        }
    }

    let mut playtime: HashMap<String, (u64, Option<String>, Option<String>)> = HashMap::new();
    {
        let mut statement = connection.prepare(
            "SELECT address, name, seconds, last_played_at FROM server_playtime WHERE profile_id = ?1",
        )?;
        let rows = statement.query_map([profile_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?;
        for row in rows {
            let (address, name, seconds, last_played_at) = row?;
            playtime.insert(address, (seconds.max(0) as u64, name, last_played_at));
        }
    }

    let mut servers = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (address, (name, created_at)) in favorites {
        seen.insert(address.clone());
        let (seconds, _stored_name, last_played_at) = playtime
            .get(&address)
            .cloned()
            .unwrap_or_else(|| (0, None, None));
        let is_default = is_default_server(&address);
        servers.push(ServerInfo {
            name: if is_default {
                DEFAULT_SERVER_NAME.to_string()
            } else {
                name
            },
            address,
            favorite: true,
            default_server: is_default,
            playtime_seconds: seconds,
            last_played_at,
            created_at: Some(created_at),
            icon_data_url: if is_default {
                default_server_icon_data_url()
            } else {
                None
            },
        });
    }
    for (address, (seconds, name, last_played_at)) in playtime {
        if seen.contains(&address) {
            continue;
        }
        let is_default = is_default_server(&address);
        let display_name = if is_default {
            DEFAULT_SERVER_NAME.to_string()
        } else {
            name.map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| address.clone())
        };
        servers.push(ServerInfo {
            address,
            name: display_name,
            favorite: false,
            default_server: is_default,
            playtime_seconds: seconds,
            last_played_at,
            created_at: None,
            icon_data_url: if is_default {
                default_server_icon_data_url()
            } else {
                None
            },
        });
    }
    if !servers.iter().any(|server| server.default_server) {
        servers.push(default_server_info());
    }

    servers.sort_by(|left, right| {
        match (left.default_server, right.default_server) {
            (true, false) => return std::cmp::Ordering::Less,
            (false, true) => return std::cmp::Ordering::Greater,
            _ => {}
        }
        match (left.favorite, right.favorite) {
            (true, false) => return std::cmp::Ordering::Less,
            (false, true) => return std::cmp::Ordering::Greater,
            _ => {}
        }
        if left.favorite {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.address.cmp(&right.address))
        } else {
            let by_date = match (&right.last_played_at, &left.last_played_at) {
                (Some(a), Some(b)) => a.cmp(b),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            };
            by_date
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
                .then_with(|| left.address.cmp(&right.address))
        }
    });
    Ok(servers)
}

/// Ajoute ou met à jour un serveur favori. Le temps de jeu déjà enregistré
/// pour cette adresse est conservé.
pub fn add_server_favorite(
    db: &Database,
    profile_id: &str,
    name: &str,
    address: &str,
) -> Result<ServerInfo, EclatError> {
    ProfileRepo::new(db).get(profile_id)?;
    let name = validate_server_name(name)?;
    let address = normalize_server_address(address)?;
    let is_default = is_default_server(&address);
    let name = if is_default {
        DEFAULT_SERVER_NAME.to_string()
    } else {
        name
    };
    let now = Utc::now().to_rfc3339();
    let connection = db.connect()?;
    connection.execute(
        "INSERT INTO server_favorites (profile_id, address, name, created_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(profile_id, address) DO UPDATE SET name = excluded.name",
        params![profile_id, &address, &name, &now],
    )?;
    connection.execute(
        "UPDATE server_playtime SET name = ?3 WHERE profile_id = ?1 AND address = ?2",
        params![profile_id, &address, &name],
    )?;
    let created_at: String = connection.query_row(
        "SELECT created_at FROM server_favorites WHERE profile_id = ?1 AND address = ?2",
        params![profile_id, &address],
        |row| row.get(0),
    )?;
    let (seconds, last_played_at): (i64, Option<String>) = connection
        .query_row(
            "SELECT seconds, last_played_at FROM server_playtime
             WHERE profile_id = ?1 AND address = ?2",
            params![profile_id, &address],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .unwrap_or((0, None));
    Ok(ServerInfo {
        address,
        name,
        favorite: true,
        default_server: is_default,
        playtime_seconds: seconds.max(0) as u64,
        last_played_at,
        created_at: Some(created_at),
        icon_data_url: if is_default {
            default_server_icon_data_url()
        } else {
            None
        },
    })
}

/// Retire un serveur des favoris. Son temps de jeu est conservé.
pub fn remove_server_favorite(
    db: &Database,
    profile_id: &str,
    address: &str,
) -> Result<bool, EclatError> {
    ProfileRepo::new(db).get(profile_id)?;
    let address = normalize_server_address(address)?;
    let connection = db.connect()?;
    let changed = connection.execute(
        "DELETE FROM server_favorites WHERE profile_id = ?1 AND address = ?2",
        params![profile_id, &address],
    )?;
    Ok(changed > 0)
}

/// Un intervalle de jeu mesuré sur un serveur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerInterval {
    pub address: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub seconds: u64,
}

enum LogEvent {
    Connect(String),
    Disconnect,
}

fn message_after_thread(line: &str) -> &str {
    // Format habituel : `[12:34:56] [Render thread/INFO]: message`.
    if let Some(index) = line.rfind("]: ") {
        return &line[index + 3..];
    }
    if let Some(index) = line.rfind("]:") {
        return &line[index + 2..];
    }
    line
}

fn parse_connection_host(text: &str) -> Option<String> {
    let rest = text.trim();
    let (host, port) = if let Some((host, port)) = rest.rsplit_once(',') {
        let port = port.trim().parse::<u16>().ok()?;
        (host.trim(), port)
    } else {
        (rest, 25565)
    };
    if host.is_empty() {
        return None;
    }
    let candidate = if port == 25565 {
        host.to_string()
    } else {
        format!("{host}:{port}")
    };
    normalize_server_address(&candidate).ok()
}

fn parse_log_event(line: &str) -> Option<LogEvent> {
    let message = message_after_thread(line);
    if let Some(index) = message.find("Connecting to ") {
        let rest = &message[index + "Connecting to ".len()..];
        return parse_connection_host(rest).map(LogEvent::Connect);
    }
    let lower = message.to_ascii_lowercase();
    if lower.contains("disconnected from server")
        || lower.contains("connection closed")
        || lower.contains("stopping singleplayer server")
        || lower.contains("lost connection")
        || lower.trim_start().starts_with("disconnected")
    {
        return Some(LogEvent::Disconnect);
    }
    None
}

fn parse_line_time(line: &str, started_at: DateTime<Utc>, ended_at: DateTime<Utc>, fallback: DateTime<Utc>) -> DateTime<Utc> {
    let trimmed = line.trim_start();
    let Some(rest) = trimmed.strip_prefix('[') else {
        return fallback;
    };
    let Some(close) = rest.find(']') else {
        return fallback;
    };
    let time_text = &rest[..close];
    let time_part = time_text.split('.').next().unwrap_or(time_text);
    let Ok(time) = NaiveTime::parse_from_str(time_part, "%H:%M:%S") else {
        return fallback;
    };
    let base_date: NaiveDate = started_at.with_timezone(&Local).date_naive();
    let mut candidates: Vec<DateTime<Utc>> = Vec::with_capacity(3);
    for offset in [-1i64, 0, 1] {
        if let Some(date) = base_date.checked_add_signed(chrono::Duration::days(offset)) {
            let naive = date.and_time(time);
            if let Some(local) = Local.from_local_datetime(&naive).earliest() {
                candidates.push(local.with_timezone(&Utc));
            }
        }
    }
    if candidates.is_empty() {
        return fallback;
    }
    let lower_bound = started_at.max(fallback);
    if let Some(candidate) = candidates
        .iter()
        .copied()
        .filter(|candidate| *candidate >= lower_bound && *candidate <= ended_at)
        .min()
    {
        return candidate;
    }
    if let Some(candidate) = candidates
        .iter()
        .copied()
        .filter(|candidate| *candidate >= started_at && *candidate <= ended_at)
        .min_by_key(|candidate| {
            let diff = (*candidate - fallback).num_seconds().abs();
            diff
        })
    {
        return candidate;
    }
    // Horodatage hors de l'intervalle : on le borne à l'intérieur.
    let best = candidates
        .into_iter()
        .min_by_key(|candidate| {
            if *candidate < started_at {
                (started_at - *candidate).num_seconds().abs()
            } else if *candidate > ended_at {
                (*candidate - ended_at).num_seconds().abs()
            } else {
                0
            }
        })
        .unwrap_or(fallback);
    best.clamp(started_at, ended_at)
}

/// Analyse le journal Minecraft et renvoie les intervalles passés sur chaque
/// serveur entre `started_at` et `ended_at`. Fonction pure, testable.
pub fn server_intervals_from_log(
    text: &str,
    started_at: DateTime<Utc>,
    ended_at: DateTime<Utc>,
) -> Vec<ServerInterval> {
    let ended_at = ended_at.max(started_at);
    let mut intervals: Vec<ServerInterval> = Vec::new();
    let mut active: Option<(String, DateTime<Utc>)> = None;
    let mut last_time = started_at;

    let mut push_interval = |address: String, start: DateTime<Utc>, end: DateTime<Utc>| {
        let start = start.clamp(started_at, ended_at);
        let end = end.clamp(started_at, ended_at);
        let seconds = (end - start).num_seconds().max(0) as u64;
        if seconds >= 1 {
            intervals.push(ServerInterval {
                address,
                started_at: start,
                ended_at: end,
                seconds,
            });
        }
    };

    for line in text.lines() {
        let Some(event) = parse_log_event(line) else {
            continue;
        };
        let event_time = parse_line_time(line, started_at, ended_at, last_time);
        match event {
            LogEvent::Connect(address) => {
                if let Some((previous_address, start)) = active.take() {
                    push_interval(previous_address, start, event_time);
                }
                active = Some((address, event_time));
                last_time = event_time;
            }
            LogEvent::Disconnect => {
                if let Some((previous_address, start)) = active.take() {
                    push_interval(previous_address, start, event_time);
                }
                last_time = event_time;
            }
        }
    }
    if let Some((address, start)) = active.take() {
        push_interval(address, start, ended_at);
    }
    merge_intervals(intervals)
}

fn merge_intervals(intervals: Vec<ServerInterval>) -> Vec<ServerInterval> {
    let mut merged: Vec<ServerInterval> = Vec::new();
    for interval in intervals {
        if let Some(last) = merged
            .iter_mut()
            .find(|existing| existing.address == interval.address)
        {
            last.ended_at = last.ended_at.max(interval.ended_at);
            last.seconds = last.seconds.saturating_add(interval.seconds);
        } else {
            merged.push(interval);
        }
    }
    merged
}

fn read_log_tail(path: &Path, max_bytes: u64) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = length.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if start > 0 {
        if let Some(newline) = bytes.iter().position(|byte| *byte == b'\n') {
            bytes.drain(..=newline);
        }
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Enregistre le temps passé sur chaque serveur d'après le journal Minecraft
/// de l'instance. Le fichier est lu par sa fin (8 Mo) pour rester borné.
pub(crate) fn attribute_server_playtime_from_log(
    db: &Database,
    instance_dir: &Path,
    profile_id: &str,
    started_at: DateTime<Utc>,
    ended_at: DateTime<Utc>,
) -> Result<(), EclatError> {
    let log_path = instance_dir.join("logs").join("latest.log");
    let Some(text) = read_log_tail(&log_path, 8 * 1024 * 1024) else {
        return Ok(());
    };
    let intervals = server_intervals_from_log(&text, started_at, ended_at);
    record_server_intervals(db, profile_id, &intervals)
}

pub(crate) fn record_server_intervals(
    db: &Database,
    profile_id: &str,
    intervals: &[ServerInterval],
) -> Result<(), EclatError> {
    if intervals.is_empty() {
        return Ok(());
    }
    let mut connection = db.connect()?;
    let transaction = connection.transaction()?;
    for interval in intervals {
        if interval.seconds == 0 {
            continue;
        }
        let favorite_name: Option<String> = transaction
            .query_row(
                "SELECT name FROM server_favorites WHERE profile_id = ?1 AND address = ?2",
                params![profile_id, &interval.address],
                |row| row.get(0),
            )
            .optional()?;
        let existing: Option<(Option<String>, Option<String>)> = transaction
            .query_row(
                "SELECT name, last_played_at FROM server_playtime
                 WHERE profile_id = ?1 AND address = ?2",
                params![profile_id, &interval.address],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let (existing_name, existing_last) = existing.unwrap_or((None, None));
        let name = favorite_name.or(existing_name);
        let candidate_last = interval.ended_at.to_rfc3339();
        let last_played_at = match existing_last {
            Some(previous) if previous >= candidate_last => previous,
            _ => candidate_last,
        };
        transaction.execute(
            "INSERT INTO server_playtime (profile_id, address, name, seconds, last_played_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(profile_id, address) DO UPDATE SET
                 seconds = seconds + excluded.seconds,
                 last_played_at = excluded.last_played_at,
                 name = COALESCE(excluded.name, server_playtime.name)",
            params![
                profile_id,
                &interval.address,
                name,
                interval.seconds as i64,
                last_played_at
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration as ChronoDuration;
    use core_profiles::model::{LoaderKind, NewProfile};

    fn setup() -> (tempfile::TempDir, Database, String) {
        let directory = tempfile::tempdir().expect("temp dir");
        let db = Database::open(directory.path().join("eclat.db")).expect("db");
        let profile = ProfileRepo::new(&db)
            .create(NewProfile {
                name: "Test".to_string(),
                player_name: Some("Joueur".to_string()),
                description: None,
                mc_version: "26.4".to_string(),
                loader: LoaderKind::Vanilla,
                loader_version: None,
                ram_mb: 2048,
            })
            .expect("profile");
        (directory, db, profile.id)
    }

    #[test]
    fn normalizes_server_addresses() {
        assert_eq!(normalize_server_address(" Play.Example.com ").unwrap(), "play.example.com");
        assert_eq!(normalize_server_address("play.example.com:25565").unwrap(), "play.example.com");
        assert_eq!(normalize_server_address("192.168.1.20:25566").unwrap(), "192.168.1.20:25566");
        assert_eq!(normalize_server_address("localhost:25565").unwrap(), "localhost");
        for invalid in [
            "",
            "   ",
            "http://play.example.com",
            "play example.com",
            "play.example.com:0",
            "play.example.com:70000",
            "play.example.com:abc",
            "play.example.com/chemin",
            "play..example.com",
            "-",
            "éxample.com",
        ] {
            assert!(normalize_server_address(invalid).is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn keeps_playtime_when_adding_and_removing_a_favorite() {
        let (_dir, db, profile_id) = setup();
        let started = Utc::now() - ChronoDuration::hours(2);
        let ended = started + ChronoDuration::seconds(1800);
        record_server_intervals(
            &db,
            &profile_id,
            &[ServerInterval {
                address: "play.example.com".to_string(),
                started_at: started,
                ended_at: ended,
                seconds: 1800,
            }],
        )
        .expect("record");

        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 2);
        assert!(servers[0].default_server);
        assert_eq!(servers[0].address, DEFAULT_SERVER_ADDRESS);
        let play = servers
            .iter()
            .find(|server| server.address == "play.example.com")
            .expect("serveur visité");
        assert!(!play.favorite);
        assert!(!play.default_server);
        assert_eq!(play.playtime_seconds, 1800);
        assert_eq!(play.name, "play.example.com");

        let favorite = add_server_favorite(&db, &profile_id, "  Mon serveur  ", "Play.Example.com:25565")
            .expect("add favorite");
        assert_eq!(favorite.name, "Mon serveur");
        assert_eq!(favorite.address, "play.example.com");
        assert!(favorite.favorite);
        assert!(!favorite.default_server);
        assert!(favorite.icon_data_url.is_none());
        assert_eq!(favorite.playtime_seconds, 1800);
        assert!(favorite.created_at.is_some());

        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 2);
        let play = servers
            .iter()
            .find(|server| server.address == "play.example.com")
            .expect("serveur favori");
        assert!(play.favorite);
        assert_eq!(play.name, "Mon serveur");

        // Un second ajout met à jour le nom sans créer de doublon.
        add_server_favorite(&db, &profile_id, "Nouveau nom", "play.example.com").expect("rename");
        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 2);
        let play = servers
            .iter()
            .find(|server| server.address == "play.example.com")
            .expect("serveur renommé");
        assert_eq!(play.name, "Nouveau nom");

        assert!(remove_server_favorite(&db, &profile_id, "play.example.com").expect("remove"));
        assert!(!remove_server_favorite(&db, &profile_id, "play.example.com").expect("remove again"));
        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 2);
        let play = servers
            .iter()
            .find(|server| server.address == "play.example.com")
            .expect("serveur visité");
        assert!(!play.favorite);
        assert_eq!(play.playtime_seconds, 1800);
    }

    #[test]
    fn favorite_without_playtime_is_listed_first() {
        let (_dir, db, profile_id) = setup();
        add_server_favorite(&db, &profile_id, "Zèbre", "zebre.example.com").expect("add z");
        add_server_favorite(&db, &profile_id, "Alpha", "alpha.example.com").expect("add a");
        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 3);
        assert!(servers[0].default_server);
        assert_eq!(servers[0].address, DEFAULT_SERVER_ADDRESS);
        assert!(!servers[0].favorite);
        assert!(servers[1].favorite);
        assert_eq!(servers[1].name, "Alpha");
        assert_eq!(servers[1].playtime_seconds, 0);
        assert!(servers[1].last_played_at.is_none());
        assert!(servers[2].favorite);
        assert_eq!(servers[2].name, "Zèbre");
    }

    #[test]
    fn always_lists_the_official_server_first_with_its_icon() {
        let (_dir, db, profile_id) = setup();
        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 1);
        let official = &servers[0];
        assert_eq!(official.name, "Astralith");
        assert_eq!(official.address, "nexus.exilone.fr:9014");
        assert!(official.default_server);
        assert!(!official.favorite);
        assert_eq!(official.playtime_seconds, 0);
        assert!(official
            .icon_data_url
            .as_deref()
            .is_some_and(|url| url.starts_with("data:image/png;base64,")));

        // Ajouter le serveur officiel aux favoris garde son nom et une seule entrée.
        let favorite = add_server_favorite(&db, &profile_id, "Autre nom", "Nexus.Exilone.Fr:9014")
            .expect("favori");
        assert_eq!(favorite.name, "Astralith");
        assert!(favorite.favorite);
        assert!(favorite.default_server);
        assert!(favorite.icon_data_url.is_some());
        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 1);
        assert!(servers[0].favorite);
        assert!(servers[0].default_server);
        assert_eq!(servers[0].name, "Astralith");
        assert!(servers[0].icon_data_url.is_some());

        // Le retirer des favoris le laisse dans la liste comme serveur par défaut.
        assert!(remove_server_favorite(&db, &profile_id, "nexus.exilone.fr:9014").expect("retrait"));
        let servers = list_servers(&db, &profile_id).expect("list");
        assert_eq!(servers.len(), 1);
        assert!(!servers[0].favorite);
        assert!(servers[0].default_server);
    }

    #[test]
    fn rejects_invalid_favorite_names_and_profiles() {
        let (_dir, db, profile_id) = setup();
        assert!(add_server_favorite(&db, &profile_id, "   ", "play.example.com").is_err());
        assert!(add_server_favorite(&db, &profile_id, &"a".repeat(33), "play.example.com").is_err());
        assert!(add_server_favorite(&db, &profile_id, "Nom\ninterdit", "play.example.com").is_err());
        assert!(add_server_favorite(&db, "inconnu", "Nom", "play.example.com").is_err());
        assert!(list_servers(&db, "inconnu").is_err());
    }

    fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
            .single()
            .expect("utc")
    }

    #[test]
    fn parses_connect_and_disconnect_from_a_log() {
        let started = utc(2026, 12, 16, 10, 0, 0);
        let ended = utc(2026, 12, 16, 10, 30, 0);
        // Utilise des heures locales : construis le journal à partir de
        // l'heure locale correspondante pour rester indépendant du fuseau.
        let local_start = started.with_timezone(&Local);
        let fmt = |offset_seconds: i64| -> String {
            let moment = local_start + ChronoDuration::seconds(offset_seconds);
            moment.format("%H:%M:%S").to_string()
        };
        let log = format!(
            "[{}] [Render thread/INFO]: Connecting to play.example.com, 25565\n\
             [{}] [Render thread/INFO]: Disconnected from server\n",
            fmt(60),
            fmt(60 + 600)
        );
        let intervals = server_intervals_from_log(&log, started, ended);
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].address, "play.example.com");
        assert_eq!(intervals[0].seconds, 600);
    }

    #[test]
    fn nested_connection_and_missing_disconnect_are_merged_by_server() {
        let started = utc(2026, 12, 16, 10, 0, 0);
        let ended = utc(2026, 12, 16, 11, 0, 0);
        let local_start = started.with_timezone(&Local);
        let fmt = |offset_seconds: i64| -> String {
            let moment = local_start + ChronoDuration::seconds(offset_seconds);
            moment.format("%H:%M:%S").to_string()
        };
        let log = format!(
            "[{}] [Render thread/INFO]: Connecting to play.example.com, 25565\n\
             [{}] [Render thread/INFO]: Connecting to other.example.com, 25566\n\
             [{}] [Render thread/INFO]: Connection closed\n",
            fmt(0),
            fmt(300),
            fmt(600)
        );
        let intervals = server_intervals_from_log(&log, started, ended);
        let first = intervals.iter().find(|i| i.address == "play.example.com").expect("first");
        let second = intervals.iter().find(|i| i.address == "other.example.com:25566").expect("second");
        assert_eq!(first.seconds, 300);
        assert_eq!(second.seconds, 300);

        let log_without_disconnect = format!(
            "[{}] [Render thread/INFO]: Connecting to play.example.com, 25565\n",
            fmt(120)
        );
        let intervals = server_intervals_from_log(&log_without_disconnect, started, ended);
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].seconds, 58 * 60);
    }

    #[test]
    fn handles_midnight_rollover() {
        // Choisis une heure locale proche de minuit pour tester le changement de jour.
        let local_day = Local::now().date_naive();
        let start_naive = local_day.and_hms_opt(23, 50, 0).expect("start");
        let Some(started_local) = Local.from_local_datetime(&start_naive).earliest() else {
            return;
        };
        let started = started_local.with_timezone(&Utc);
        let ended = started + ChronoDuration::minutes(30);
        let log = " [23:55:00] [Render thread/INFO]: Connecting to late.example.com, 25565\n\
                   [00:10:00] [Render thread/INFO]: Disconnected from server\n";
        let intervals = server_intervals_from_log(log, started, ended);
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].seconds, 15 * 60);
    }

    #[test]
    fn ignores_lines_without_connection() {
        let started = utc(2026, 12, 16, 10, 0, 0);
        let ended = utc(2026, 12, 16, 10, 30, 0);
        let log = "[10:05:00] [Render thread/INFO]: Connecting to \n\
                   [10:06:00] [Render thread/INFO]: Failed to connect\n\
                   [10:07:00] [Render thread/INFO]: Connecting to http://bad, 25565\n";
        assert!(server_intervals_from_log(log, started, ended).is_empty());
    }
}
