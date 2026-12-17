//! Lecture des mondes locaux d'un profil.
//!
//! Les informations viennent du jeu lui-même : `level.dat` (NBT compressé
//! gzip) pour le nom, la version, le mode de jeu et la dernière partie, et
//! `stats/<uuid>.json` pour le temps de jeu enregistré par Minecraft.

use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::{SecondsFormat, TimeZone, Utc};
use core_profiles::model::Profile;
use eclat_core::{error::EclatError, paths::AppPaths};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};

const MAX_LEVEL_DAT_BYTES: u64 = 8 * 1024 * 1024;
const MAX_NBT_DECOMPRESSED_BYTES: u64 = 64 * 1024 * 1024;
const MAX_NBT_DEPTH: usize = 64;
const MAX_STATS_BYTES: u64 = 8 * 1024 * 1024;
const MAX_ICON_BYTES: u64 = 512 * 1024;
const MAX_WORLD_ENTRIES: usize = 200_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldInfo {
    pub folder_name: String,
    pub name: String,
    pub version_name: Option<String>,
    pub version_id: Option<i32>,
    pub game_mode: Option<i32>,
    pub hardcore: bool,
    pub last_played_at: Option<String>,
    pub size_bytes: u64,
    pub playtime_seconds: u64,
    pub icon_data_url: Option<String>,
}

/// UUID hors ligne de Minecraft (`OfflinePlayer:<pseudo>`), sans tirets.
pub fn offline_uuid_hex(player_name: &str) -> String {
    use md5::{Digest, Md5};
    let digest = Md5::digest(format!("OfflinePlayer:{player_name}").as_bytes());
    let mut bytes: [u8; 16] = digest.into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut out = String::with_capacity(32);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Liste les mondes de l'instance du profil. Un dossier sans `level.dat`
/// lisible reste listé avec le nom du dossier et les informations connues.
pub fn list_worlds(
    paths: &AppPaths,
    profile: &Profile,
    fallback_player_name: &str,
) -> Result<Vec<WorldInfo>, EclatError> {
    let instance = paths.instance_dir(&profile.id)?;
    let saves = instance.join("saves");
    let entries = match std::fs::read_dir(&saves) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let player_name = profile
        .player_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| fallback_player_name.trim());
    let player_name = if player_name.is_empty() {
        "Joueur"
    } else {
        player_name
    };
    let uuid = offline_uuid_hex(player_name);

    let mut worlds = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let folder_name = entry.file_name().to_string_lossy().to_string();
        if folder_name.is_empty() {
            continue;
        }
        let dir = entry.path();
        let level_path = dir.join("level.dat");
        let level_metadata = std::fs::metadata(&level_path).ok().filter(|meta| meta.is_file());
        let fallback_time = level_metadata
            .as_ref()
            .and_then(|meta| meta.modified().ok())
            .or_else(|| std::fs::metadata(&dir).ok().and_then(|meta| meta.modified().ok()))
            .map(|modified| chrono::DateTime::<Utc>::from(modified).to_rfc3339_opts(SecondsFormat::Secs, true));

        let mut info = WorldInfo {
            folder_name: folder_name.clone(),
            name: folder_name.clone(),
            version_name: None,
            version_id: None,
            game_mode: None,
            hardcore: false,
            last_played_at: fallback_time,
            size_bytes: 0,
            playtime_seconds: 0,
            icon_data_url: None,
        };

        if let Some(metadata) = level_metadata {
            if metadata.len() <= MAX_LEVEL_DAT_BYTES {
                if let Ok(Some(fields)) = read_level_dat(&level_path) {
                    apply_level_fields(&mut info, fields, &folder_name);
                }
            }
        }
        info.size_bytes = directory_size(&dir);
        info.playtime_seconds = world_playtime(&dir, &uuid);
        info.icon_data_url = read_icon_data_url(&dir);
        worlds.push(info);
    }

    worlds.sort_by(|left, right| {
        let by_date = match (&right.last_played_at, &left.last_played_at) {
            (Some(a), Some(b)) => a.cmp(b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        };
        by_date
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.folder_name.cmp(&right.folder_name))
    });
    Ok(worlds)
}

fn apply_level_fields(info: &mut WorldInfo, fields: LevelFields, folder_name: &str) {
    if let Some(name) = fields.level_name {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            info.name = trimmed.to_string();
        }
    } else {
        info.name = folder_name.to_string();
    }
    info.version_name = fields
        .version_name
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    info.version_id = fields.version_id;
    info.game_mode = fields.game_type;
    info.hardcore = fields.hardcore;
    if let Some(millis) = fields.last_played {
        if let Some(moment) = Utc.timestamp_millis_opt(millis).single() {
            info.last_played_at = Some(moment.to_rfc3339_opts(SecondsFormat::Secs, true));
        }
    }
}

// ---------------------------------------------------------------------------
// level.dat : NBT compressé gzip
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct LevelFields {
    level_name: Option<String>,
    version_name: Option<String>,
    version_id: Option<i32>,
    game_type: Option<i32>,
    hardcore: bool,
    last_played: Option<i64>,
}

struct NbtCursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> NbtCursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], ()> {
        if count > self.remaining() {
            return Err(());
        }
        let slice = &self.data[self.pos..self.pos + count];
        self.pos += count;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, ()> {
        Ok(self.take(1)?[0])
    }

    fn i8(&mut self) -> Result<i8, ()> {
        Ok(self.u8()? as i8)
    }

    fn u16(&mut self) -> Result<u16, ()> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn i32(&mut self) -> Result<i32, ()> {
        let bytes = self.take(4)?;
        Ok(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn i64(&mut self) -> Result<i64, ()> {
        let bytes = self.take(8)?;
        Ok(i64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn skip(&mut self, count: usize) -> Result<(), ()> {
        self.take(count).map(|_| ())
    }

    fn string(&mut self) -> Result<String, ()> {
        let length = self.u16()? as usize;
        let bytes = self.take(length)?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }
}

fn read_level_dat(path: &Path) -> Result<Option<LevelFields>, ()> {
    let file = std::fs::File::open(path).map_err(|_| ())?;
    let metadata = file.metadata().map_err(|_| ())?;
    if metadata.len() > MAX_LEVEL_DAT_BYTES {
        return Err(());
    }
    let decoder = GzDecoder::new(std::io::BufReader::new(file));
    let mut limited = decoder.take(MAX_NBT_DECOMPRESSED_BYTES + 1);
    let mut bytes = Vec::new();
    limited.read_to_end(&mut bytes).map_err(|_| ())?;
    if bytes.len() as u64 > MAX_NBT_DECOMPRESSED_BYTES {
        return Err(());
    }
    parse_level_dat(&bytes)
}

fn parse_level_dat(data: &[u8]) -> Result<Option<LevelFields>, ()> {
    let mut cursor = NbtCursor::new(data);
    let root_tag = cursor.u8()?;
    if root_tag != 10 {
        return Ok(None);
    }
    cursor.string()?; // nom de la racine, généralement vide
    let mut fields = LevelFields::default();
    let mut found = false;
    loop {
        let tag = cursor.u8()?;
        if tag == 0 {
            break;
        }
        let name = cursor.string()?;
        if tag == 10 && name == "Data" {
            parse_data_compound(&mut cursor, &mut fields, 1)?;
            found = true;
        } else {
            skip_payload(&mut cursor, tag, 1)?;
        }
    }
    Ok(if found { Some(fields) } else { None })
}

fn parse_data_compound(
    cursor: &mut NbtCursor<'_>,
    fields: &mut LevelFields,
    depth: usize,
) -> Result<(), ()> {
    if depth > MAX_NBT_DEPTH {
        return Err(());
    }
    loop {
        let tag = cursor.u8()?;
        if tag == 0 {
            break;
        }
        let name = cursor.string()?;
        match (name.as_str(), tag) {
            ("LevelName", 8) => fields.level_name = Some(cursor.string()?),
            ("GameType", 3) => fields.game_type = Some(cursor.i32()?),
            ("hardcore", 1) => fields.hardcore = cursor.i8()? != 0,
            ("LastPlayed", 4) => fields.last_played = Some(cursor.i64()?),
            ("Version", 10) => parse_version_compound(cursor, fields, depth + 1)?,
            _ => skip_payload(cursor, tag, depth + 1)?,
        }
    }
    Ok(())
}

fn parse_version_compound(
    cursor: &mut NbtCursor<'_>,
    fields: &mut LevelFields,
    depth: usize,
) -> Result<(), ()> {
    if depth > MAX_NBT_DEPTH {
        return Err(());
    }
    loop {
        let tag = cursor.u8()?;
        if tag == 0 {
            break;
        }
        let name = cursor.string()?;
        match (name.as_str(), tag) {
            ("Name", 8) => fields.version_name = Some(cursor.string()?),
            ("Id", 3) => fields.version_id = Some(cursor.i32()?),
            _ => skip_payload(cursor, tag, depth + 1)?,
        }
    }
    Ok(())
}

fn checked_len(cursor: &NbtCursor<'_>, count: i32, size: usize) -> Result<usize, ()> {
    if count < 0 {
        return Err(());
    }
    let count = count as usize;
    let bytes = count.checked_mul(size).ok_or(())?;
    if bytes > cursor.remaining() {
        return Err(());
    }
    Ok(count)
}

fn skip_payload(cursor: &mut NbtCursor<'_>, tag: u8, depth: usize) -> Result<(), ()> {
    if depth > MAX_NBT_DEPTH {
        return Err(());
    }
    match tag {
        1 => cursor.skip(1),
        2 => cursor.skip(2),
        3 => cursor.skip(4),
        4 => cursor.skip(8),
        5 => cursor.skip(4),
        6 => cursor.skip(8),
        7 => {
            let count = cursor.i32()?;
            let count = checked_len(cursor, count, 1)?;
            cursor.skip(count)
        }
        8 => {
            let length = cursor.u16()? as usize;
            cursor.skip(length)
        }
        9 => {
            let element = cursor.u8()?;
            let count = cursor.i32()?;
            if count < 0 {
                return Err(());
            }
            let count = count as usize;
            if element == 0 {
                return if count == 0 { Ok(()) } else { Err(()) };
            }
            // Chaque élément occupe au moins un octet : borne la boucle par
            // les octets restants pour éviter une liste malveillante géante.
            if count > cursor.remaining() {
                return Err(());
            }
            for _ in 0..count {
                skip_payload(cursor, element, depth + 1)?;
            }
            Ok(())
        }
        10 => {
            loop {
                let inner = cursor.u8()?;
                if inner == 0 {
                    break;
                }
                cursor.string()?;
                skip_payload(cursor, inner, depth + 1)?;
            }
            Ok(())
        }
        11 => {
            let count = cursor.i32()?;
            let count = checked_len(cursor, count, 4)?;
            cursor.skip(count.checked_mul(4).ok_or(())?)
        }
        12 => {
            let count = cursor.i32()?;
            let count = checked_len(cursor, count, 8)?;
            cursor.skip(count.checked_mul(8).ok_or(())?)
        }
        _ => Err(()),
    }
}

// ---------------------------------------------------------------------------
// Taille, temps de jeu et icône
// ---------------------------------------------------------------------------

fn directory_size(root: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut count = 0usize;
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            if count >= MAX_WORLD_ENTRIES {
                return total;
            }
            count += 1;
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                stack.push(entry.path());
            } else if file_type.is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total = total.saturating_add(metadata.len());
                }
            }
        }
    }
    total
}

fn stats_file(world_dir: &Path, uuid_hex: &str) -> Option<PathBuf> {
    let stats_dir = world_dir.join("stats");
    let target = stats_dir.join(format!("{uuid_hex}.json"));
    if target.is_file() {
        return Some(target);
    }
    let entries = std::fs::read_dir(&stats_dir).ok()?;
    let mut candidates: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let is_json = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_json && is_file {
            candidates.push(path);
        }
    }
    if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    }
}

/// Temps de jeu enregistré par Minecraft pour un monde (secondes).
fn world_playtime(world_dir: &Path, uuid_hex: &str) -> u64 {
    let Some(path) = stats_file(world_dir, uuid_hex) else {
        return 0;
    };
    let Ok(metadata) = std::fs::metadata(&path) else {
        return 0;
    };
    if metadata.len() > MAX_STATS_BYTES {
        return 0;
    }
    let Ok(bytes) = std::fs::read(&path) else {
        return 0;
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return 0;
    };
    play_ticks_from_stats(&value) / 20
}

/// Extrait `minecraft:play_time` (ou les anciennes clés) d'un fichier stats.
/// La valeur est exprimée en ticks (20 ticks par seconde).
pub fn play_ticks_from_stats(value: &serde_json::Value) -> u64 {
    let custom = value
        .get("stats")
        .and_then(|stats| stats.get("minecraft:custom"))
        .or_else(|| value.get("minecraft:custom"));
    let Some(map) = custom.and_then(|entry| entry.as_object()) else {
        return 0;
    };
    for key in ["minecraft:play_time", "play_time", "stat.playOneMinute"] {
        if let Some(ticks) = map.get(key).and_then(|entry| entry.as_u64()) {
            return ticks;
        }
    }
    0
}

const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

fn read_icon_data_url(world_dir: &Path) -> Option<String> {
    let path = world_dir.join("icon.png");
    let metadata = std::fs::metadata(&path).ok()?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_ICON_BYTES {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    if !bytes.starts_with(&PNG_MAGIC) {
        return None;
    }
    Some(format!("data:image/png;base64,{}", base64_encode(&bytes)))
}

/// Encodeur base64 standard (RFC 4648) avec remplissage, sans dépendance.
fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let first = chunk[0] as u32;
        let second = chunk.get(1).copied().unwrap_or(0) as u32;
        let third = chunk.get(2).copied().unwrap_or(0) as u32;
        let combined = (first << 16) | (second << 8) | third;
        out.push(TABLE[((combined >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((combined >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((combined >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(combined & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use core_profiles::model::{LoaderKind, NewProfile};
    use core_profiles::repo::ProfileRepo;
    use flate2::write::GzEncoder;
    use flate2::Compression;

    fn string_tag(name: &str, value: &str) -> Vec<u8> {
        let mut bytes = vec![8u8];
        bytes.extend((name.len() as u16).to_be_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend((value.len() as u16).to_be_bytes());
        bytes.extend(value.as_bytes());
        bytes
    }

    fn int_tag(name: &str, value: i32) -> Vec<u8> {
        let mut bytes = vec![3u8];
        bytes.extend((name.len() as u16).to_be_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend(value.to_be_bytes());
        bytes
    }

    fn long_tag(name: &str, value: i64) -> Vec<u8> {
        let mut bytes = vec![4u8];
        bytes.extend((name.len() as u16).to_be_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend(value.to_be_bytes());
        bytes
    }

    fn byte_tag(name: &str, value: i8) -> Vec<u8> {
        let mut bytes = vec![1u8];
        bytes.extend((name.len() as u16).to_be_bytes());
        bytes.extend(name.as_bytes());
        bytes.push(value as u8);
        bytes
    }

    fn compound(name: &str, children: &[Vec<u8>]) -> Vec<u8> {
        let mut bytes = vec![10u8];
        bytes.extend((name.len() as u16).to_be_bytes());
        bytes.extend(name.as_bytes());
        for child in children {
            bytes.extend(child);
        }
        bytes.push(0);
        bytes
    }

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).expect("write gzip");
        encoder.finish().expect("finish gzip")
    }

    fn level_dat_bytes(name: &str, version: &str, hardcore: bool) -> Vec<u8> {
        let version_tag = compound(
            "Version",
            &[string_tag("Name", version), int_tag("Id", 3955)],
        );
        let data = compound(
            "Data",
            &[
                string_tag("LevelName", name),
                int_tag("GameType", 1),
                byte_tag("hardcore", i8::from(hardcore)),
                long_tag("LastPlayed", 1_700_000_000_000),
                version_tag,
            ],
        );
        let mut root = vec![10u8, 0, 0];
        root.extend(data);
        root.push(0);
        root
    }

    fn setup_profile() -> (tempfile::TempDir, AppPaths, Profile) {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        paths.ensure().expect("paths");
        let db = eclat_core::db::Database::open(paths.db_file()).expect("db");
        let profile = ProfileRepo::new(&db)
            .create(NewProfile {
                name: "Test".to_string(),
                player_name: Some("Rudy_26".to_string()),
                description: None,
                mc_version: "26.4".to_string(),
                loader: LoaderKind::Vanilla,
                loader_version: None,
                ram_mb: 2048,
            })
            .expect("profile");
        (directory, paths, profile)
    }

    #[test]
    fn offline_uuid_is_deterministic_and_has_version_three_bits() {
        let uuid = offline_uuid_hex("Rudy_26");
        assert_eq!(uuid.len(), 32);
        assert_eq!(uuid, offline_uuid_hex("Rudy_26"));
        assert!(uuid.chars().all(|character| character.is_ascii_hexdigit()));
        assert_eq!(&uuid[12..13], "3");
        assert!(matches!(&uuid[16..17], "8" | "9" | "a" | "b"));
        assert_ne!(uuid, offline_uuid_hex("AutreNom"));
    }

    #[test]
    fn parses_gzipped_level_dat() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("level.dat");
        std::fs::write(&path, gzip(&level_dat_bytes("Monde survie", "1.21.1", true))).expect("write");
        let fields = read_level_dat(&path).expect("read").expect("data");
        assert_eq!(fields.level_name.as_deref(), Some("Monde survie"));
        assert_eq!(fields.version_name.as_deref(), Some("1.21.1"));
        assert_eq!(fields.version_id, Some(3955));
        assert_eq!(fields.game_type, Some(1));
        assert!(fields.hardcore);
        assert_eq!(fields.last_played, Some(1_700_000_000_000));
    }

    #[test]
    fn rejects_truncated_or_huge_nbt() {
        assert!(parse_level_dat(&[10, 0]).is_err());
        assert!(parse_level_dat(&[10, 0, 0, 9, 0, 1, b'X', 0, 0x7f, 0xff, 0xff, 0xff, 0]).is_err());
        assert!(parse_level_dat(&[10, 0, 0, 1, 0, 1, b'X', 0xff]).is_err());
        assert!(parse_level_dat(&[10, 0, 0, 99, 0, 0]).is_err());
    }

    #[test]
    fn reads_playtime_from_stats() {
        let ticks = serde_json::json!({
            "stats": {
                "minecraft:custom": {
                    "minecraft:play_time": 72_000,
                    "minecraft:walk_one_cm": 10
                }
            }
        });
        assert_eq!(play_ticks_from_stats(&ticks), 72_000);
        assert_eq!(play_ticks_from_stats(&ticks) / 20, 3_600);
        let legacy = serde_json::json!({
            "minecraft:custom": { "stat.playOneMinute": 1_200 }
        });
        assert_eq!(play_ticks_from_stats(&legacy), 1_200);
        assert_eq!(play_ticks_from_stats(&serde_json::json!({"stats": {}})), 0);
    }

    #[test]
    fn lists_worlds_with_info_playtime_and_icon() {
        let (_dir, paths, profile) = setup_profile();
        let saves = paths.instance_dir(&profile.id).expect("instance").join("saves");
        let world = saves.join("Monde survie");
        std::fs::create_dir_all(world.join("stats")).expect("stats dir");
        std::fs::write(world.join("level.dat"), gzip(&level_dat_bytes("Monde survie", "1.21.1", true)))
            .expect("level.dat");
        let uuid = offline_uuid_hex("Rudy_26");
        std::fs::write(
            world.join("stats").join(format!("{uuid}.json")),
            serde_json::json!({
                "stats": { "minecraft:custom": { "minecraft:play_time": 72_000 } }
            })
            .to_string(),
        )
        .expect("stats");
        let mut icon = PNG_MAGIC.to_vec();
        icon.extend_from_slice(b"fake-png");
        std::fs::write(world.join("icon.png"), icon).expect("icon");

        // Monde sans level.dat mais avec un seul fichier stats (repli).
        let second = saves.join("Ancien monde");
        std::fs::create_dir_all(second.join("stats")).expect("second stats");
        std::fs::write(
            second.join("stats").join("autre.json"),
            serde_json::json!({
                "stats": { "minecraft:custom": { "minecraft:play_time": 400 } }
            })
            .to_string(),
        )
        .expect("second stats");
        // Fichier isolé dans saves : ignoré.
        std::fs::write(saves.join("notes.txt"), b"x").expect("file");

        let worlds = list_worlds(&paths, &profile, "Joueur").expect("list");
        assert_eq!(worlds.len(), 2);
        let first = worlds.iter().find(|w| w.folder_name == "Monde survie").expect("survie");
        assert_eq!(first.name, "Monde survie");
        assert_eq!(first.version_name.as_deref(), Some("1.21.1"));
        assert_eq!(first.version_id, Some(3955));
        assert_eq!(first.game_mode, Some(1));
        assert!(first.hardcore);
        assert_eq!(first.playtime_seconds, 3_600);
        assert!(first.last_played_at.as_deref().is_some_and(|value| value.starts_with("2023-11-14")));
        assert!(first.size_bytes > 0);
        assert!(first.icon_data_url.as_deref().is_some_and(|value| value.starts_with("data:image/png;base64,")));
        // Premier tri : Monde survie (LastPlayed 2023) avant Ancien monde
        // (LastPlayed absent, date de dossier actuelle) ? Non : le monde sans
        // LastPlayed utilise la date du dossier (maintenant), donc il passe
        // en premier. On vérifie la cohérence du tri par date décroissante.
        let dates: Vec<&str> = worlds.iter().filter_map(|w| w.last_played_at.as_deref()).collect();
        let mut sorted = dates.clone();
        sorted.sort_by(|a, b| b.cmp(a));
        assert_eq!(dates, sorted);

        let second = worlds.iter().find(|w| w.folder_name == "Ancien monde").expect("ancien");
        assert_eq!(second.name, "Ancien monde");
        assert_eq!(second.playtime_seconds, 20);
        assert!(second.version_name.is_none());
        assert!(second.icon_data_url.is_none());
    }

    #[test]
    fn missing_saves_folder_returns_empty_list() {
        let (_dir, paths, profile) = setup_profile();
        assert!(list_worlds(&paths, &profile, "Joueur").expect("list").is_empty());
    }

    #[test]
    fn base64_matches_reference_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn invalid_icon_is_ignored() {
        let directory = tempfile::tempdir().expect("temp dir");
        std::fs::write(directory.path().join("icon.png"), b"not a png").expect("write");
        assert!(read_icon_data_url(directory.path()).is_none());
    }
}
