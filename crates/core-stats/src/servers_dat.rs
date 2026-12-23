//! Serveur officiel et liste multijoueur de Minecraft (`servers.dat`).
//!
//! Minecraft lit la liste de ses serveurs dans `<instance>/servers.dat`, un
//! fichier NBT non compressé. Éclat y ajoute ou met à jour le serveur officiel
//! Astralith avec son icône, sans retirer ni modifier les serveurs du joueur.
//! Un fichier illisible ou trop volumineux n'est jamais écrasé.

use std::path::Path;

use eclat_core::error::EclatError;

pub const DEFAULT_SERVER_NAME: &str = "Astralith";
pub const DEFAULT_SERVER_ADDRESS: &str = "nexus.exilone.fr:9014";
/// Nom affiché dans la liste Multijoueur de Minecraft (codes de couleur `§`).
pub const DEFAULT_SERVER_DISPLAY_NAME: &str = "§6§lAstralith §8» §eRejoins l'aventure !";
/// Icône PNG 64 × 64 du serveur, encodée en base64 pour `servers.dat`.
pub const DEFAULT_SERVER_ICON_BASE64: &str = include_str!("astralith_icon.b64");

const MAX_SERVERS_DAT_BYTES: usize = 4 * 1024 * 1024;
const MAX_NBT_DEPTH: usize = 16;
const MAX_NBT_ITEMS: usize = 100_000;

const TAG_END: u8 = 0;
const TAG_BYTE: u8 = 1;
const TAG_SHORT: u8 = 2;
const TAG_INT: u8 = 3;
const TAG_LONG: u8 = 4;
const TAG_FLOAT: u8 = 5;
const TAG_DOUBLE: u8 = 6;
const TAG_BYTE_ARRAY: u8 = 7;
const TAG_STRING: u8 = 8;
const TAG_LIST: u8 = 9;
const TAG_COMPOUND: u8 = 10;
const TAG_INT_ARRAY: u8 = 11;
const TAG_LONG_ARRAY: u8 = 12;

fn unreadable_servers_dat() -> EclatError {
    EclatError::Validation(
        "Le fichier servers.dat de Minecraft est illisible ; le serveur Astralith n'a pas pu y être ajouté."
            .to_string(),
    )
}

fn oversized_servers_dat() -> EclatError {
    EclatError::Validation(
        "Le fichier servers.dat de Minecraft est trop volumineux pour être mis à jour."
            .to_string(),
    )
}

/// Ajoute ou met à jour le serveur officiel dans `<instance>/servers.dat`.
/// Le fichier est créé s'il manque et réécrit via un fichier temporaire.
pub fn ensure_default_server_in_instance(instance_dir: &Path) -> Result<(), EclatError> {
    let path = instance_dir.join("servers.dat");
    let existing = match std::fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let mut root = match &existing {
        Some(bytes) => {
            if bytes.len() > MAX_SERVERS_DAT_BYTES {
                return Err(oversized_servers_dat());
            }
            parse_root(bytes).map_err(|_| unreadable_servers_dat())?
        }
        None => Tag::Compound(Vec::new()),
    };
    if !upsert_default_server(&mut root)? {
        return Ok(());
    }
    let encoded = encode_root(&root).map_err(|_| unreadable_servers_dat())?;
    if encoded.len() > MAX_SERVERS_DAT_BYTES {
        return Err(oversized_servers_dat());
    }
    std::fs::create_dir_all(instance_dir)?;
    let temp_path = instance_dir.join("servers.dat.eclat-tmp");
    std::fs::write(&temp_path, &encoded)?;
    if let Err(error) = std::fs::rename(&temp_path, &path) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(error.into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// NBT générique (lecture et écriture), borné en taille et en profondeur
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(u8, Vec<Tag>),
    Compound(Vec<(String, Tag)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl Tag {
    fn type_id(&self) -> u8 {
        match self {
            Tag::Byte(_) => TAG_BYTE,
            Tag::Short(_) => TAG_SHORT,
            Tag::Int(_) => TAG_INT,
            Tag::Long(_) => TAG_LONG,
            Tag::Float(_) => TAG_FLOAT,
            Tag::Double(_) => TAG_DOUBLE,
            Tag::ByteArray(_) => TAG_BYTE_ARRAY,
            Tag::String(_) => TAG_STRING,
            Tag::List(_, _) => TAG_LIST,
            Tag::Compound(_) => TAG_COMPOUND,
            Tag::IntArray(_) => TAG_INT_ARRAY,
            Tag::LongArray(_) => TAG_LONG_ARRAY,
        }
    }
}

struct NbtReader<'a> {
    data: &'a [u8],
    pos: usize,
    remaining_items: usize,
}

impl<'a> NbtReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            remaining_items: MAX_NBT_ITEMS,
        }
    }

    fn read_bytes(&mut self, count: usize) -> Result<&'a [u8], ()> {
        let end = self.pos.checked_add(count).ok_or(())?;
        if end > self.data.len() {
            return Err(());
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, ()> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_i8(&mut self) -> Result<i8, ()> {
        Ok(self.read_u8()? as i8)
    }

    fn read_u16(&mut self) -> Result<u16, ()> {
        let bytes: [u8; 2] = self.read_bytes(2)?.try_into().map_err(|_| ())?;
        Ok(u16::from_be_bytes(bytes))
    }

    fn read_i16(&mut self) -> Result<i16, ()> {
        let bytes: [u8; 2] = self.read_bytes(2)?.try_into().map_err(|_| ())?;
        Ok(i16::from_be_bytes(bytes))
    }

    fn read_i32(&mut self) -> Result<i32, ()> {
        let bytes: [u8; 4] = self.read_bytes(4)?.try_into().map_err(|_| ())?;
        Ok(i32::from_be_bytes(bytes))
    }

    fn read_u32(&mut self) -> Result<u32, ()> {
        let bytes: [u8; 4] = self.read_bytes(4)?.try_into().map_err(|_| ())?;
        Ok(u32::from_be_bytes(bytes))
    }

    fn read_i64(&mut self) -> Result<i64, ()> {
        let bytes: [u8; 8] = self.read_bytes(8)?.try_into().map_err(|_| ())?;
        Ok(i64::from_be_bytes(bytes))
    }

    fn read_u64(&mut self) -> Result<u64, ()> {
        let bytes: [u8; 8] = self.read_bytes(8)?.try_into().map_err(|_| ())?;
        Ok(u64::from_be_bytes(bytes))
    }

    fn read_string(&mut self) -> Result<String, ()> {
        let length = self.read_u16()? as usize;
        let bytes = self.read_bytes(length)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| ())
    }

    fn read_length(&mut self) -> Result<usize, ()> {
        let value = self.read_i32()?;
        if value < 0 {
            return Err(());
        }
        Ok(value as usize)
    }

    fn take_item(&mut self) -> Result<(), ()> {
        if self.remaining_items == 0 {
            return Err(());
        }
        self.remaining_items -= 1;
        Ok(())
    }

    fn read_payload(&mut self, tag_type: u8, depth: usize) -> Result<Tag, ()> {
        if depth > MAX_NBT_DEPTH {
            return Err(());
        }
        self.take_item()?;
        match tag_type {
            TAG_BYTE => Ok(Tag::Byte(self.read_i8()?)),
            TAG_SHORT => Ok(Tag::Short(self.read_i16()?)),
            TAG_INT => Ok(Tag::Int(self.read_i32()?)),
            TAG_LONG => Ok(Tag::Long(self.read_i64()?)),
            TAG_FLOAT => Ok(Tag::Float(f32::from_bits(self.read_u32()?))),
            TAG_DOUBLE => Ok(Tag::Double(f64::from_bits(self.read_u64()?))),
            TAG_BYTE_ARRAY => {
                let length = self.read_length()?;
                let bytes = self.read_bytes(length)?;
                Ok(Tag::ByteArray(bytes.to_vec()))
            }
            TAG_STRING => Ok(Tag::String(self.read_string()?)),
            TAG_LIST => {
                let element_type = self.read_u8()?;
                let length = self.read_length()?;
                if element_type == TAG_END {
                    if length != 0 {
                        return Err(());
                    }
                    return Ok(Tag::List(TAG_END, Vec::new()));
                }
                if element_type > TAG_LONG_ARRAY {
                    return Err(());
                }
                if length > self.data.len().saturating_sub(self.pos) {
                    return Err(());
                }
                let mut items = Vec::with_capacity(length.min(1024));
                for _ in 0..length {
                    items.push(self.read_payload(element_type, depth + 1)?);
                }
                Ok(Tag::List(element_type, items))
            }
            TAG_COMPOUND => {
                let mut entries = Vec::new();
                loop {
                    let entry_type = self.read_u8()?;
                    if entry_type == TAG_END {
                        break;
                    }
                    if entry_type > TAG_LONG_ARRAY {
                        return Err(());
                    }
                    let name = self.read_string()?;
                    let value = self.read_payload(entry_type, depth + 1)?;
                    entries.push((name, value));
                }
                Ok(Tag::Compound(entries))
            }
            TAG_INT_ARRAY => {
                let length = self.read_length()?;
                let needed = length.checked_mul(4).ok_or(())?;
                if needed > self.data.len().saturating_sub(self.pos) {
                    return Err(());
                }
                let mut values = Vec::with_capacity(length.min(1024));
                for _ in 0..length {
                    values.push(self.read_i32()?);
                }
                Ok(Tag::IntArray(values))
            }
            TAG_LONG_ARRAY => {
                let length = self.read_length()?;
                let needed = length.checked_mul(8).ok_or(())?;
                if needed > self.data.len().saturating_sub(self.pos) {
                    return Err(());
                }
                let mut values = Vec::with_capacity(length.min(1024));
                for _ in 0..length {
                    values.push(self.read_i64()?);
                }
                Ok(Tag::LongArray(values))
            }
            _ => Err(()),
        }
    }
}

fn parse_root(data: &[u8]) -> Result<Tag, ()> {
    let mut reader = NbtReader::new(data);
    let root_type = reader.read_u8()?;
    if root_type != TAG_COMPOUND {
        return Err(());
    }
    let _root_name = reader.read_string()?;
    let root = reader.read_payload(TAG_COMPOUND, 0)?;
    if reader.pos != data.len() {
        return Err(());
    }
    Ok(root)
}

fn write_length(out: &mut Vec<u8>, length: usize) -> Result<(), ()> {
    if length > i32::MAX as usize {
        return Err(());
    }
    out.extend((length as i32).to_be_bytes());
    Ok(())
}

fn write_string(out: &mut Vec<u8>, value: &str) -> Result<(), ()> {
    if value.len() > u16::MAX as usize {
        return Err(());
    }
    out.extend((value.len() as u16).to_be_bytes());
    out.extend(value.as_bytes());
    Ok(())
}

fn write_payload(out: &mut Vec<u8>, tag: &Tag, depth: usize) -> Result<(), ()> {
    if depth > MAX_NBT_DEPTH {
        return Err(());
    }
    match tag {
        Tag::Byte(value) => out.push(*value as u8),
        Tag::Short(value) => out.extend(value.to_be_bytes()),
        Tag::Int(value) => out.extend(value.to_be_bytes()),
        Tag::Long(value) => out.extend(value.to_be_bytes()),
        Tag::Float(value) => out.extend(value.to_bits().to_be_bytes()),
        Tag::Double(value) => out.extend(value.to_bits().to_be_bytes()),
        Tag::ByteArray(bytes) => {
            write_length(out, bytes.len())?;
            out.extend(bytes);
        }
        Tag::String(value) => write_string(out, value)?,
        Tag::List(element_type, items) => {
            let actual_type = match items.first() {
                Some(first) => first.type_id(),
                None => *element_type,
            };
            if items.iter().any(|item| item.type_id() != actual_type) {
                return Err(());
            }
            out.push(actual_type);
            write_length(out, items.len())?;
            for item in items {
                write_payload(out, item, depth + 1)?;
            }
        }
        Tag::Compound(entries) => {
            for (name, value) in entries {
                out.push(value.type_id());
                write_string(out, name)?;
                write_payload(out, value, depth + 1)?;
            }
            out.push(TAG_END);
        }
        Tag::IntArray(values) => {
            write_length(out, values.len())?;
            for value in values {
                out.extend(value.to_be_bytes());
            }
        }
        Tag::LongArray(values) => {
            write_length(out, values.len())?;
            for value in values {
                out.extend(value.to_be_bytes());
            }
        }
    }
    Ok(())
}

fn encode_root(root: &Tag) -> Result<Vec<u8>, ()> {
    let Tag::Compound(_) = root else {
        return Err(());
    };
    let mut out = Vec::new();
    out.push(TAG_COMPOUND);
    write_string(&mut out, "")?;
    write_payload(&mut out, root, 0)?;
    Ok(out)
}

// ---------------------------------------------------------------------------
// Fusion du serveur officiel dans la liste `servers`
// ---------------------------------------------------------------------------

fn compound_get<'a>(entries: &'a [(String, Tag)], key: &str) -> Option<&'a Tag> {
    entries
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn compound_set(entries: &mut Vec<(String, Tag)>, key: &str, value: Tag) -> bool {
    if let Some((_, existing)) = entries.iter_mut().find(|(name, _)| name == key) {
        if *existing == value {
            false
        } else {
            *existing = value;
            true
        }
    } else {
        entries.push((key.to_string(), value));
        true
    }
}

fn server_ip(entry: &Tag) -> Option<&str> {
    let Tag::Compound(fields) = entry else {
        return None;
    };
    match compound_get(fields, "ip") {
        Some(Tag::String(ip)) => Some(ip.as_str()),
        _ => None,
    }
}

fn is_default_server_ip(ip: &str) -> bool {
    ip.trim().eq_ignore_ascii_case(DEFAULT_SERVER_ADDRESS)
}

fn upsert_default_server(root: &mut Tag) -> Result<bool, EclatError> {
    let Tag::Compound(root_fields) = root else {
        return Err(unreadable_servers_dat());
    };
    if compound_get(root_fields, "servers").is_none() {
        root_fields.push((
            "servers".to_string(),
            Tag::List(TAG_COMPOUND, Vec::new()),
        ));
    }
    let Some((_, servers_tag)) = root_fields.iter_mut().find(|(name, _)| name == "servers") else {
        return Err(unreadable_servers_dat());
    };
    let Tag::List(element_type, servers) = servers_tag else {
        return Err(unreadable_servers_dat());
    };
    if *element_type != TAG_COMPOUND {
        return Err(unreadable_servers_dat());
    }
    if let Some(index) = servers
        .iter()
        .position(|entry| server_ip(entry).is_some_and(is_default_server_ip))
    {
        let Tag::Compound(fields) = &mut servers[index] else {
            return Err(unreadable_servers_dat());
        };
        let mut changed = compound_set(
            fields,
            "name",
            Tag::String(DEFAULT_SERVER_DISPLAY_NAME.to_string()),
        );
        changed |= compound_set(
            fields,
            "icon",
            Tag::String(DEFAULT_SERVER_ICON_BASE64.to_string()),
        );
        return Ok(changed);
    }
    servers.push(Tag::Compound(vec![
        (
            "ip".to_string(),
            Tag::String(DEFAULT_SERVER_ADDRESS.to_string()),
        ),
        (
            "name".to_string(),
            Tag::String(DEFAULT_SERVER_DISPLAY_NAME.to_string()),
        ),
        (
            "icon".to_string(),
            Tag::String(DEFAULT_SERVER_ICON_BASE64.to_string()),
        ),
    ]));
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compound_value<'a>(entries: &'a [(String, Tag)], key: &str) -> &'a Tag {
        compound_get(entries, key).unwrap_or_else(|| panic!("champ {key} absent"))
    }

    fn read_servers(path: &Path) -> (Vec<(String, Tag)>, Vec<Tag>) {
        let bytes = std::fs::read(path).expect("lire servers.dat");
        let root = parse_root(&bytes).expect("NBT valide");
        let Tag::Compound(fields) = root else {
            panic!("racine compound");
        };
        let Tag::List(TAG_COMPOUND, servers) = compound_value(&fields, "servers").clone() else {
            panic!("liste servers");
        };
        (fields, servers)
    }

    #[test]
    fn creates_servers_dat_with_the_official_server() {
        let dir = tempfile::tempdir().expect("dossier");
        ensure_default_server_in_instance(dir.path()).expect("écriture");
        let (fields, servers) = read_servers(&dir.path().join("servers.dat"));
        assert_eq!(fields.len(), 1);
        assert_eq!(servers.len(), 1);
        let Tag::Compound(entry) = &servers[0] else {
            panic!("entrée compound");
        };
        assert_eq!(
            compound_value(entry, "ip"),
            &Tag::String(DEFAULT_SERVER_ADDRESS.to_string())
        );
        assert_eq!(
            compound_value(entry, "name"),
            &Tag::String(DEFAULT_SERVER_DISPLAY_NAME.to_string())
        );
        assert_eq!(
            compound_value(entry, "icon"),
            &Tag::String(DEFAULT_SERVER_ICON_BASE64.to_string())
        );
        assert!(DEFAULT_SERVER_ICON_BASE64.starts_with("iVBORw0KGgo"));
        assert!(DEFAULT_SERVER_ICON_BASE64.len() > 1000);
    }

    #[test]
    fn keeps_existing_servers_and_fields_when_appending() {
        let dir = tempfile::tempdir().expect("dossier");
        let existing = Tag::Compound(vec![
            (
                "servers".to_string(),
                Tag::List(
                    TAG_COMPOUND,
                    vec![Tag::Compound(vec![
                        (
                            "ip".to_string(),
                            Tag::String("play.example.com".to_string()),
                        ),
                        ("name".to_string(), Tag::String("Mon serveur".to_string())),
                        ("icon".to_string(), Tag::String("ancienne-icone".to_string())),
                        ("acceptTextures".to_string(), Tag::Byte(1)),
                    ])],
                ),
            ),
            ("custom".to_string(), Tag::Int(42)),
        ]);
        let path = dir.path().join("servers.dat");
        std::fs::write(&path, encode_root(&existing).expect("encodage")).expect("écriture");

        ensure_default_server_in_instance(dir.path()).expect("fusion");
        let (fields, servers) = read_servers(&path);
        assert_eq!(compound_value(&fields, "custom"), &Tag::Int(42));
        assert_eq!(servers.len(), 2);
        let Tag::Compound(first) = &servers[0] else {
            panic!("première entrée");
        };
        assert_eq!(
            compound_value(first, "ip"),
            &Tag::String("play.example.com".to_string())
        );
        assert_eq!(
            compound_value(first, "name"),
            &Tag::String("Mon serveur".to_string())
        );
        assert_eq!(
            compound_value(first, "icon"),
            &Tag::String("ancienne-icone".to_string())
        );
        assert_eq!(compound_value(first, "acceptTextures"), &Tag::Byte(1));
        let Tag::Compound(second) = &servers[1] else {
            panic!("seconde entrée");
        };
        assert_eq!(
            compound_value(second, "ip"),
            &Tag::String(DEFAULT_SERVER_ADDRESS.to_string())
        );

        // Un second passage ne change rien au fichier.
        let before = std::fs::read(&path).expect("relire");
        ensure_default_server_in_instance(dir.path()).expect("second passage");
        let after = std::fs::read(&path).expect("relire");
        assert_eq!(before, after);
    }

    #[test]
    fn updates_an_existing_official_server_entry_without_duplicate() {
        let dir = tempfile::tempdir().expect("dossier");
        let existing = Tag::Compound(vec![(
            "servers".to_string(),
            Tag::List(
                TAG_COMPOUND,
                vec![
                    Tag::Compound(vec![
                        (
                            "ip".to_string(),
                            Tag::String("play.example.com".to_string()),
                        ),
                        ("name".to_string(), Tag::String("Mon serveur".to_string())),
                    ]),
                    Tag::Compound(vec![
                        (
                            "ip".to_string(),
                            Tag::String("NEXUS.EXILONE.FR:9014".to_string()),
                        ),
                        ("name".to_string(), Tag::String("Ancien nom".to_string())),
                        ("acceptTextures".to_string(), Tag::Byte(0)),
                    ]),
                ],
            ),
        )]);
        let path = dir.path().join("servers.dat");
        std::fs::write(&path, encode_root(&existing).expect("encodage")).expect("écriture");

        ensure_default_server_in_instance(dir.path()).expect("mise à jour");
        let (_fields, servers) = read_servers(&path);
        assert_eq!(servers.len(), 2);
        let Tag::Compound(entry) = &servers[1] else {
            panic!("entrée Astralith");
        };
        assert_eq!(
            compound_value(entry, "ip"),
            &Tag::String("NEXUS.EXILONE.FR:9014".to_string())
        );
        assert_eq!(
            compound_value(entry, "name"),
            &Tag::String(DEFAULT_SERVER_DISPLAY_NAME.to_string())
        );
        assert_eq!(
            compound_value(entry, "icon"),
            &Tag::String(DEFAULT_SERVER_ICON_BASE64.to_string())
        );
        assert_eq!(compound_value(entry, "acceptTextures"), &Tag::Byte(0));
    }

    #[test]
    fn rejects_malformed_or_oversized_files_without_overwriting() {
        let dir = tempfile::tempdir().expect("dossier");
        let path = dir.path().join("servers.dat");
        std::fs::write(&path, b"pas du nbt").expect("écriture");
        assert!(ensure_default_server_in_instance(dir.path()).is_err());
        assert_eq!(std::fs::read(&path).expect("relire"), b"pas du nbt");
        assert!(!dir.path().join("servers.dat.eclat-tmp").exists());

        let wrong_list = Tag::Compound(vec![(
            "servers".to_string(),
            Tag::List(TAG_STRING, vec![Tag::String("x".to_string())]),
        )]);
        let wrong_bytes = encode_root(&wrong_list).expect("encodage");
        std::fs::write(&path, &wrong_bytes).expect("écriture");
        assert!(ensure_default_server_in_instance(dir.path()).is_err());
        assert_eq!(std::fs::read(&path).expect("relire"), wrong_bytes);

        let huge = vec![0u8; MAX_SERVERS_DAT_BYTES + 1];
        std::fs::write(&path, &huge).expect("écriture");
        assert!(ensure_default_server_in_instance(dir.path()).is_err());
        assert_eq!(std::fs::read(&path).expect("relire").len(), huge.len());
    }

    #[test]
    fn round_trips_all_nbt_tag_types() {
        let root = Tag::Compound(vec![
            ("byte".to_string(), Tag::Byte(-7)),
            ("short".to_string(), Tag::Short(-1234)),
            ("int".to_string(), Tag::Int(123_456)),
            ("long".to_string(), Tag::Long(-9_000_000_000)),
            ("float".to_string(), Tag::Float(1.5)),
            ("double".to_string(), Tag::Double(-2.25)),
            (
                "bytes".to_string(),
                Tag::ByteArray(vec![0, 1, 254, 255]),
            ),
            ("text".to_string(), Tag::String("Astralith §6» é".to_string())),
            (
                "empty_list".to_string(),
                Tag::List(TAG_COMPOUND, Vec::new()),
            ),
            (
                "strings".to_string(),
                Tag::List(
                    TAG_STRING,
                    vec![Tag::String("a".to_string()), Tag::String("b".to_string())],
                ),
            ),
            (
                "nested".to_string(),
                Tag::Compound(vec![("flag".to_string(), Tag::Byte(1))]),
            ),
            ("ints".to_string(), Tag::IntArray(vec![1, -2, 3])),
            (
                "longs".to_string(),
                Tag::LongArray(vec![4, -5, 6]),
            ),
        ]);
        let encoded = encode_root(&root).expect("encodage");
        assert_eq!(parse_root(&encoded).expect("lecture"), root);
        assert!(parse_root(&encoded[..encoded.len() - 1]).is_err());
        assert!(parse_root(b"").is_err());
    }
}
