//! Sauvegardes des mondes et des configurations d'une instance.
//!
//! Une sauvegarde est une archive zip avec un manifeste `eclat-backup.json`.
//! Toute archive sans ce manifeste est refusée : elle pourrait écraser des
//! fichiers qui n'appartiennent pas à Éclat Launcher.

pub mod model;
pub mod transfer;

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};

use chrono::Local;
use core_profiles::model::Profile;
use eclat_core::{error::EclatError, paths::AppPaths};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub use model::{
    BackupInfo, BackupKind, BackupManifest, RestoreReport, APP_TAG, FORMAT_VERSION, MANIFEST_NAME,
};
pub use transfer::{
    export_all_data, import_all_data, FullExportManifest, FullExportReport, FullImportReport,
    FULL_EXPORT_APP, FULL_EXPORT_FORMAT, FULL_EXPORT_MANIFEST,
};

/// Folders copied from the instance. Anything else (mods, options of other
/// tools) stays untouched.
const TARGET_DIRS: [&str; 5] = [
    "saves",
    "config",
    "resourcepacks",
    "shaderpacks",
    "screenshots",
];
const TARGET_FILES: [&str; 2] = ["options.txt", "servers.dat"];

pub(crate) const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
pub(crate) const MAX_JSON_BYTES: u64 = 8 * 1024 * 1024;
pub(crate) const MAX_ENTRY_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub(crate) const MAX_RESTORE_BYTES: u64 = 8 * 1024 * 1024 * 1024;
pub(crate) const MAX_BACKUP_ARCHIVE_BYTES: u64 = 4 * 1024 * 1024 * 1024;
pub(crate) const MAX_FULL_IMPORT_BYTES: u64 = 16 * 1024 * 1024 * 1024;
pub(crate) const MAX_FULL_IMPORT_BACKUPS: usize = 500;
const MAX_RESTORE_ENTRIES: usize = 20_000;

/// Lit un texte sans jamais dépasser `max` octets.
pub(crate) fn read_string_limited<R: Read>(mut reader: R, max: u64) -> Result<String, EclatError> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| EclatError::Internal("Un fichier n'a pas pu être lu.".to_string()))?;
    if bytes.len() as u64 > max {
        return Err(EclatError::Validation(
            "Un fichier de l'archive est trop volumineux.".to_string(),
        ));
    }
    String::from_utf8(bytes).map_err(|_| {
        EclatError::Validation("Un fichier de l'archive est illisible.".to_string())
    })
}

/// Copie en flux en refusant de dépasser la taille d'une entrée et le total.
pub(crate) fn copy_limited<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    entry_limit: u64,
    total_limit: u64,
    total_used: &mut u64,
) -> Result<u64, EclatError> {
    let mut buffer = [0u8; 64 * 1024];
    let mut copied = 0u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|_| EclatError::Internal("Un fichier de l'archive n'a pas pu être lu.".to_string()))?;
        if read == 0 {
            break;
        }
        copied = copied.saturating_add(read as u64);
        if copied > entry_limit {
            return Err(EclatError::Validation(
                "Un fichier de l'archive est trop volumineux.".to_string(),
            ));
        }
        if total_used.saturating_add(read as u64) > total_limit {
            return Err(EclatError::Validation(
                "Cette archive dépasse la taille maximale autorisée.".to_string(),
            ));
        }
        writer
            .write_all(&buffer[..read])
            .map_err(|_| EclatError::Internal("Un fichier n'a pas pu être écrit sur le disque.".to_string()))?;
        *total_used = total_used.saturating_add(read as u64);
    }
    Ok(copied)
}

fn is_allowed_restore_path(relative: &Path) -> bool {
    let mut components = relative.components();
    let Some(Component::Normal(first)) = components.next() else {
        return false;
    };
    let Some(first) = first.to_str() else {
        return false;
    };
    if TARGET_FILES.contains(&first) {
        return components.next().is_none();
    }
    TARGET_DIRS.contains(&first)
}

fn validate_restore_components(relative: &Path) -> Result<(), EclatError> {
    for component in relative.components() {
        let Component::Normal(value) = component else {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        };
        let Some(text) = value.to_str() else {
            return Err(EclatError::Validation(
                "La sauvegarde contient un nom de fichier interdit.".to_string(),
            ));
        };
        eclat_core::paths::validate_file_component(text)?;
    }
    Ok(())
}

fn ensure_no_symlink(instance: &Path, relative: &Path) -> Result<(), EclatError> {
    let mut current = instance.to_path_buf();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        };
        current.push(part);
        if let Ok(metadata) = std::fs::symlink_metadata(&current) {
            if metadata.file_type().is_symlink() {
                return Err(EclatError::Validation(
                    "La restauration refuse de suivre un lien symbolique.".to_string(),
                ));
            }
        }
    }
    Ok(())
}

fn part_of(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_os_string();
    name.push(".eclat-restore.part");
    PathBuf::from(name)
}

fn backup_of(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_os_string();
    name.push(".eclat-restore.bak");
    PathBuf::from(name)
}

pub(crate) fn replace_file(temporary: &Path, destination: &Path) -> Result<(), EclatError> {
    let backup = backup_of(destination);
    let _ = std::fs::remove_file(&backup);
    let had_previous = destination.exists();
    if had_previous {
        std::fs::rename(destination, &backup)
            .map_err(|error| io_error("Fichier non remplacé", error))?;
    }
    if let Err(error) = std::fs::rename(temporary, destination) {
        if had_previous {
            let _ = std::fs::rename(&backup, destination);
        }
        return Err(io_error("Fichier non enregistré", error));
    }
    if had_previous {
        let _ = std::fs::remove_file(&backup);
    }
    Ok(())
}

fn zip_file_stem(file_name: &str) -> Option<&str> {
    let extension_start = file_name.len().checked_sub(4)?;
    if !file_name.is_char_boundary(extension_start) {
        return None;
    }
    let (stem, extension) = file_name.split_at(extension_start);
    if extension.eq_ignore_ascii_case(".zip") {
        Some(stem)
    } else {
        None
    }
}

fn io_error(context: &str, error: std::io::Error) -> EclatError {
    EclatError::Internal(format!("{context} : {error}"))
}

fn zip_error(context: &str, error: zip::result::ZipError) -> EclatError {
    EclatError::Internal(format!("{context} : {error}"))
}

/// Create a backup of one profile instance. The archive is written to a
/// temporary `.part` file first, then renamed, so an interrupted write never
/// leaves a broken backup in the list.
pub fn create_backup(
    paths: &AppPaths,
    profile: &Profile,
    kind: BackupKind,
) -> Result<BackupInfo, EclatError> {
    let instance = paths.instance_dir(&profile.id)?;
    match std::fs::symlink_metadata(&instance) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(EclatError::Validation(
                "Le dossier de l'instance est un lien symbolique : sauvegarde refusée.".to_string(),
            ));
        }
        Ok(metadata) if metadata.is_dir() => {}
        _ => {
            return Err(EclatError::NotFound(
                "Cette instance n'existe pas encore. Lance le jeu une première fois.".to_string(),
            ));
        }
    }

    let entries = collect_entries(&instance)?;
    if entries.is_empty() {
        return Err(EclatError::Validation(
            "Aucun monde ni réglage à sauvegarder dans cette instance.".to_string(),
        ));
    }

    let manifest = BackupManifest {
        format: FORMAT_VERSION,
        app: APP_TAG.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        profile_id: profile.id.clone(),
        profile_name: profile.name.clone(),
        mc_version: profile.mc_version.clone(),
        loader: profile.loader.as_str().to_string(),
        created_at: Local::now().to_rfc3339(),
        kind,
    };

    let directory = paths.backups_dir().join(&profile.id);
    std::fs::create_dir_all(&directory)?;

    let stamp = Local::now().format("%Y-%m-%d_%H%M%S").to_string();
    let file_name = unique_file_name(&directory, &stamp, kind);
    let final_path = directory.join(&file_name);
    let part_path = directory.join(format!("{file_name}.part"));

    let write_result = write_archive(&part_path, &instance, &entries, &manifest);
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&part_path);
        return Err(error);
    }
    std::fs::rename(&part_path, &final_path).map_err(|error| {
        let _ = std::fs::remove_file(&part_path);
        io_error("La sauvegarde n'a pas pu être finalisée", error)
    })?;

    let size_bytes = std::fs::metadata(&final_path)?.len();
    Ok(BackupInfo {
        id: file_name.trim_end_matches(".zip").to_string(),
        profile_id: profile.id.clone(),
        profile_name: profile.name.clone(),
        file_name,
        path: final_path.to_string_lossy().to_string(),
        size_bytes,
        created_at: manifest.created_at,
        kind,
        mc_version: profile.mc_version.clone(),
    })
}

fn unique_file_name(directory: &Path, stamp: &str, kind: BackupKind) -> String {
    let base = format!("{stamp}_{}", kind.file_suffix());
    let mut candidate = format!("{base}.zip");
    let mut index = 2;
    while directory.join(&candidate).exists() {
        candidate = format!("{base}-{index}.zip");
        index += 1;
    }
    candidate
}

/// Walk the saved folders and files. Symbolic links are skipped so a backup
/// cannot escape the instance folder.
fn collect_entries(instance: &Path) -> Result<Vec<(String, bool)>, EclatError> {
    let mut entries = Vec::new();
    for folder in TARGET_DIRS {
        let root = instance.join(folder);
        let Ok(metadata) = std::fs::symlink_metadata(&root) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            entries.push((folder.to_string(), true));
            walk(&root, folder, &mut entries)?;
        }
    }
    for file in TARGET_FILES {
        let path = instance.join(file);
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_file() {
            entries.push((file.to_string(), false));
        }
    }
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(entries)
}

fn walk(
    directory: &Path,
    prefix: &str,
    entries: &mut Vec<(String, bool)>,
) -> Result<(), EclatError> {
    let mut children: Vec<PathBuf> = std::fs::read_dir(directory)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    children.sort();
    for child in children {
        let metadata = std::fs::symlink_metadata(&child)?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        let Some(name) = child.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let relative = format!("{prefix}/{name}");
        if metadata.is_dir() {
            entries.push((relative.clone(), true));
            walk(&child, &relative, entries)?;
        } else if metadata.is_file() {
            entries.push((relative, false));
        }
    }
    Ok(())
}

fn write_archive(
    destination: &Path,
    instance: &Path,
    entries: &[(String, bool)],
    manifest: &BackupManifest,
) -> Result<(), EclatError> {
    let file = File::create(destination).map_err(|error| io_error("Archive non créée", error))?;
    let mut writer = ZipWriter::new(BufWriter::new(file));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);

    let manifest_json = serde_json::to_vec_pretty(manifest)?;
    writer
        .start_file(MANIFEST_NAME, options)
        .map_err(|error| zip_error("Manifeste non écrit", error))?;
    writer
        .write_all(&manifest_json)
        .map_err(|error| io_error("Manifeste non écrit", error))?;

    for (relative, is_dir) in entries {
        if *is_dir {
            writer
                .add_directory(format!("{relative}/"), options)
                .map_err(|error| zip_error("Dossier non ajouté", error))?;
            continue;
        }
        let source = instance.join(relative);
        let mut source_file =
            File::open(&source).map_err(|error| io_error("Fichier non lu", error))?;
        writer
            .start_file(relative.as_str(), options)
            .map_err(|error| zip_error("Fichier non ajouté", error))?;
        std::io::copy(&mut source_file, &mut writer)
            .map_err(|error| io_error("Fichier non copié", error))?;
    }

    let mut buffer = writer
        .finish()
        .map_err(|error| zip_error("Archive non finalisée", error))?;
    buffer
        .flush()
        .map_err(|error| io_error("Archive non finalisée", error))?;
    Ok(())
}

/// List every readable Éclat backup for every profile. Foreign or corrupt zips
/// are ignored: they are not ours and must not appear as restorable.
pub fn list_backups(paths: &AppPaths) -> Result<Vec<BackupInfo>, EclatError> {
    let root = paths.backups_dir();
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut backups = Vec::new();
    let mut profile_dirs = Vec::new();
    for entry in std::fs::read_dir(&root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            profile_dirs.push(entry.path());
        }
    }
    profile_dirs.sort();

    for directory in profile_dirs {
        let Some(profile_id) = directory
            .file_name()
            .and_then(|value| value.to_str())
            .map(str::to_string)
        else {
            continue;
        };
        let mut files: Vec<PathBuf> = std::fs::read_dir(&directory)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file()
                    && path
                        .extension()
                        .and_then(|value| value.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
            })
            .collect();
        files.sort();

        for path in files {
            let Ok(manifest) = read_manifest(&path) else {
                continue;
            };
            let Some(file_name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            let Ok(metadata) = std::fs::metadata(&path) else {
                continue;
            };
            // Une archive rangée dans le dossier d'un autre profil est
            // incohérente : elle ne serait ni restaurable ni supprimable.
            if manifest.profile_id != profile_id {
                continue;
            }
            let Some(stem) = zip_file_stem(file_name) else {
                continue;
            };
            backups.push(BackupInfo {
                id: stem.to_string(),
                profile_id: profile_id.clone(),
                profile_name: manifest.profile_name,
                file_name: file_name.to_string(),
                path: path.to_string_lossy().to_string(),
                size_bytes: metadata.len(),
                created_at: manifest.created_at,
                kind: manifest.kind,
                mc_version: manifest.mc_version,
            });
        }
    }

    backups.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.id.cmp(&left.id))
    });
    Ok(backups)
}

/// Intervalle minimal entre deux sauvegardes automatiques d'un même profil.
pub const AUTO_BACKUP_INTERVAL_HOURS: i64 = 24;
/// Nombre de sauvegardes automatiques conservées par profil.
pub const AUTO_BACKUP_KEEP: usize = 5;

fn parse_created_at(value: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.with_timezone(&chrono::Utc))
}

fn newest_first(left: &BackupInfo, right: &BackupInfo) -> std::cmp::Ordering {
    match (
        parse_created_at(&left.created_at),
        parse_created_at(&right.created_at),
    ) {
        (Some(left_date), Some(right_date)) => right_date
            .cmp(&left_date)
            .then_with(|| right.id.cmp(&left.id)),
        _ => right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.id.cmp(&left.id)),
    }
}

/// Indique si une sauvegarde automatique doit être créée pour ce profil :
/// aucune sauvegarde automatique, ou la plus récente date de plus de 24 h.
pub fn auto_backup_due(
    backups: &[BackupInfo],
    profile_id: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> bool {
    let latest = backups
        .iter()
        .filter(|backup| {
            backup.profile_id == profile_id && backup.kind == BackupKind::Automatic
        })
        .filter_map(|backup| parse_created_at(&backup.created_at))
        .max();
    match latest {
        Some(created) => {
            now.signed_duration_since(created)
                >= chrono::Duration::hours(AUTO_BACKUP_INTERVAL_HOURS)
        }
        None => true,
    }
}

/// Variante pratique de `auto_backup_due` avec l'heure courante.
pub fn auto_backup_due_now(backups: &[BackupInfo], profile_id: &str) -> bool {
    auto_backup_due(backups, profile_id, chrono::Utc::now())
}

/// Sauvegardes automatiques du profil au-delà des `AUTO_BACKUP_KEEP` plus
/// récentes. Les sauvegardes manuelles et celles des autres profils ne sont
/// jamais renvoyées.
pub fn automatic_backups_to_prune(backups: &[BackupInfo], profile_id: &str) -> Vec<BackupInfo> {
    let mut automatic: Vec<&BackupInfo> = backups
        .iter()
        .filter(|backup| {
            backup.profile_id == profile_id && backup.kind == BackupKind::Automatic
        })
        .collect();
    automatic.sort_by(|left, right| newest_first(left, right));
    automatic
        .into_iter()
        .skip(AUTO_BACKUP_KEEP)
        .cloned()
        .collect()
}

fn read_manifest(path: &Path) -> Result<BackupManifest, EclatError> {
    let file = File::open(path).map_err(|error| io_error("Sauvegarde non lue", error))?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|error| zip_error("Zip illisible", error))?;
    let entry = archive.by_name(MANIFEST_NAME).map_err(|_| {
        EclatError::Validation("Ce fichier n'est pas une sauvegarde Éclat.".to_string())
    })?;
    if entry.size() > MAX_MANIFEST_BYTES {
        return Err(EclatError::Validation(
            "Le manifeste de la sauvegarde est trop volumineux.".to_string(),
        ));
    }
    let content = read_string_limited(entry, MAX_MANIFEST_BYTES)?;

    let manifest: BackupManifest = serde_json::from_str(&content).map_err(|_| {
        EclatError::Validation("Le manifeste de la sauvegarde est invalide.".to_string())
    })?;
    if manifest.app != APP_TAG {
        return Err(EclatError::Validation(
            "Ce fichier n'est pas une sauvegarde Éclat.".to_string(),
        ));
    }
    if manifest.format == 0 || manifest.format > FORMAT_VERSION {
        return Err(EclatError::Validation(
            "Cette sauvegarde vient d'une version non prise en charge d'Éclat Launcher.".to_string(),
        ));
    }
    if !manifest.profile_id.is_empty() {
        eclat_core::paths::validate_id(&manifest.profile_id)?;
    }
    if manifest.profile_name.chars().count() > 64
        || manifest.profile_name.chars().any(char::is_control)
        || manifest.mc_version.trim().is_empty()
        || manifest.mc_version.chars().count() > 128
        || manifest.app_version.chars().count() > 32
    {
        return Err(EclatError::Validation(
            "Le manifeste de la sauvegarde est invalide.".to_string(),
        ));
    }
    if !matches!(
        manifest.loader.as_str(),
        "vanilla" | "fabric" | "forge" | "neoforge" | "quilt"
    ) {
        return Err(EclatError::Validation(
            "Le manifeste de la sauvegarde est invalide.".to_string(),
        ));
    }
    if chrono::DateTime::parse_from_rfc3339(manifest.created_at.trim()).is_err() {
        return Err(EclatError::Validation(
            "La date de la sauvegarde est invalide.".to_string(),
        ));
    }
    Ok(manifest)
}

/// Restore a backup into its profile instance. A safety backup is created
/// first; if that protection fails, nothing is overwritten.
pub fn restore_backup(
    paths: &AppPaths,
    profile: &Profile,
    backup_id: &str,
) -> Result<RestoreReport, EclatError> {
    eclat_core::paths::validate_file_component(backup_id)?;
    let directory = paths.backups_dir().join(&profile.id);
    let archive_path = directory.join(format!("{backup_id}.zip"));
    if !archive_path.is_file() {
        return Err(EclatError::NotFound(
            "Cette sauvegarde n'existe pas pour ce profil.".to_string(),
        ));
    }

    let manifest = read_manifest(&archive_path)?;
    if manifest.profile_id != profile.id {
        return Err(EclatError::Validation(
            "Cette sauvegarde appartient à un autre profil.".to_string(),
        ));
    }

    let instance = paths.instance_dir(&profile.id)?;
    // Un profil importé ou jamais lancé n'a pas encore de dossier : on le crée
    // pour que la sauvegarde de sécurité puisse constater qu'il est vide.
    std::fs::create_dir_all(&instance)?;
    if let Ok(metadata) = std::fs::symlink_metadata(&instance) {
        if metadata.file_type().is_symlink() {
            return Err(EclatError::Validation(
                "Le dossier de l'instance est un lien symbolique : restauration refusée.".to_string(),
            ));
        }
    }

    let file = File::open(&archive_path).map_err(|error| io_error("Sauvegarde non lue", error))?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|error| zip_error("Zip illisible", error))?;
    if archive.len() > MAX_RESTORE_ENTRIES {
        return Err(EclatError::Validation(
            "Cette sauvegarde contient trop de fichiers pour être restaurée.".to_string(),
        ));
    }

    // Première passe : toute l'archive est validée avant la moindre écriture.
    let mut entries_to_restore: Vec<(usize, PathBuf, bool)> = Vec::new();
    let mut declared_bytes = 0u64;
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| zip_error("Entrée illisible", error))?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        };
        let relative = relative.to_path_buf();
        if relative.as_os_str().is_empty() || relative == Path::new(MANIFEST_NAME) {
            continue;
        }
        if !is_allowed_restore_path(&relative) {
            return Err(EclatError::Validation(format!(
                "Cette sauvegarde contient un fichier interdit : {}",
                relative.to_string_lossy()
            )));
        }
        validate_restore_components(&relative)?;
        ensure_no_symlink(&instance, &relative)?;
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            return Err(EclatError::Validation(
                "La sauvegarde contient un lien symbolique interdit.".to_string(),
            ));
        }
        let destination = instance.join(&relative);
        if !destination.starts_with(&instance) {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        }
        let is_dir = entry.is_dir();
        if !is_dir {
            if entry.size() > MAX_ENTRY_BYTES {
                return Err(EclatError::Validation(
                    "Un fichier de la sauvegarde est trop volumineux.".to_string(),
                ));
            }
            declared_bytes = declared_bytes.saturating_add(entry.size());
            if declared_bytes > MAX_RESTORE_BYTES {
                return Err(EclatError::Validation(
                    "Cette sauvegarde dépasse la taille maximale autorisée.".to_string(),
                ));
            }
        }
        entries_to_restore.push((index, relative, is_dir));
    }

    let safety_backup_id = match create_backup(paths, profile, BackupKind::BeforeRestore) {
        Ok(info) => Some(info.id),
        // Une instance vide n'a rien à protéger. Toute autre erreur annule la
        // restauration, car les fichiers actuels pourraient être perdus.
        Err(EclatError::Validation(_)) | Err(EclatError::NotFound(_)) => None,
        Err(error) => {
            return Err(EclatError::Internal(format!(
                "La sauvegarde de sécurité a échoué, restauration annulée : {}",
                eclat_core::error::friendly_message(&error)
            )))
        }
    };

    let mut restored_files = 0usize;
    let mut total_bytes = 0u64;
    for (index, relative, is_dir) in entries_to_restore {
        let destination = instance.join(&relative);
        if is_dir {
            std::fs::create_dir_all(&destination)?;
            continue;
        }
        let mut entry = archive
            .by_index(index)
            .map_err(|error| zip_error("Entrée illisible", error))?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = part_of(&destination);
        let copy_result = (|| -> Result<(), EclatError> {
            let mut target = File::create(&temporary)
                .map_err(|error| io_error("Fichier non restauré", error))?;
            copy_limited(
                &mut entry,
                &mut target,
                MAX_ENTRY_BYTES,
                MAX_RESTORE_BYTES,
                &mut total_bytes,
            )?;
            target
                .flush()
                .map_err(|error| io_error("Fichier non restauré", error))?;
            drop(target);
            replace_file(&temporary, &destination)
        })();
        if let Err(error) = copy_result {
            let _ = std::fs::remove_file(&temporary);
            return Err(error);
        }
        restored_files += 1;
    }

    Ok(RestoreReport {
        restored_files,
        safety_backup_id,
    })
}

/// Delete one backup archive. The profile directory is removed when it becomes
/// empty.
pub fn delete_backup(
    paths: &AppPaths,
    profile_id: &str,
    backup_id: &str,
) -> Result<(), EclatError> {
    eclat_core::paths::validate_id(profile_id)?;
    eclat_core::paths::validate_file_component(backup_id)?;
    let directory = paths.backups_dir().join(profile_id);
    let path = std::fs::read_dir(&directory)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .and_then(zip_file_stem)
                    .is_some_and(|stem| stem == backup_id)
        });
    let Some(path) = path else {
        return Err(EclatError::NotFound(
            "Cette sauvegarde n'existe pas.".to_string(),
        ));
    };
    std::fs::remove_file(&path)?;
    let empty = std::fs::read_dir(&directory)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false);
    if empty {
        let _ = std::fs::remove_dir(&directory);
    }
    Ok(())
}

#[cfg(test)]
mod auto_backup_tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    fn backup(
        id: &str,
        profile_id: &str,
        kind: BackupKind,
        created_at: chrono::DateTime<Utc>,
    ) -> BackupInfo {
        BackupInfo {
            id: id.to_string(),
            profile_id: profile_id.to_string(),
            profile_name: "Test".to_string(),
            file_name: format!("{id}.zip"),
            path: format!("/tmp/{id}.zip"),
            size_bytes: 10,
            created_at: created_at.to_rfc3339(),
            kind,
            mc_version: "26.4".to_string(),
        }
    }

    fn at(day: u32, hour: u32) -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0)
            .single()
            .expect("date")
    }

    #[test]
    fn due_when_no_automatic_backup_exists() {
        let now = at(17, 12);
        assert!(auto_backup_due(&[], "profil-a", now));
        let manual = vec![backup("manual", "profil-a", BackupKind::Manual, now)];
        assert!(auto_backup_due(&manual, "profil-a", now));
        let other = vec![backup(
            "other",
            "profil-b",
            BackupKind::Automatic,
            now,
        )];
        assert!(auto_backup_due(&other, "profil-a", now));
    }

    #[test]
    fn respects_the_24_hour_interval() {
        let now = at(17, 12);
        let recent = vec![backup(
            "auto-recent",
            "profil-a",
            BackupKind::Automatic,
            at(17, 0),
        )];
        assert!(!auto_backup_due(&recent, "profil-a", now));

        let old = vec![backup(
            "auto-old",
            "profil-a",
            BackupKind::Automatic,
            at(16, 11),
        )];
        assert!(auto_backup_due(&old, "profil-a", now));

        let manual_recent = vec![backup(
            "manual",
            "profil-a",
            BackupKind::Manual,
            at(17, 11),
        )];
        assert!(auto_backup_due(&manual_recent, "profil-a", now));
    }

    #[test]
    fn prunes_only_the_oldest_automatic_backups_of_the_profile() {
        let mut list = Vec::new();
        // Sept sauvegardes automatiques, dans le désordre.
        for (id, day) in [
            ("auto-1", 10),
            ("auto-7", 16),
            ("auto-3", 12),
            ("auto-5", 14),
            ("auto-2", 11),
            ("auto-6", 15),
            ("auto-4", 13),
        ] {
            list.push(backup(id, "profil-a", BackupKind::Automatic, at(day, 12)));
        }
        list.push(backup(
            "manual-old",
            "profil-a",
            BackupKind::Manual,
            at(1, 12),
        ));
        list.push(backup(
            "other-auto",
            "profil-b",
            BackupKind::Automatic,
            at(1, 12),
        ));
        list.push(backup(
            "restore",
            "profil-a",
            BackupKind::BeforeRestore,
            at(1, 12),
        ));

        let to_prune = automatic_backups_to_prune(&list, "profil-a");
        let ids: Vec<&str> = to_prune.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, vec!["auto-2", "auto-1"]);
        // La plus récente reste prise en compte pour le délai de 24 h.
        assert!(!auto_backup_due(&list, "profil-a", at(17, 11)));
    }

    #[test]
    fn keeps_fewer_than_the_limit_untouched() {
        let list = vec![
            backup("auto-1", "profil-a", BackupKind::Automatic, at(1, 0)),
            backup("auto-2", "profil-a", BackupKind::Automatic, at(2, 0)),
        ];
        assert!(automatic_backups_to_prune(&list, "profil-a").is_empty());
    }
}
