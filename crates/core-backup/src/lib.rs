//! Sauvegardes des mondes et des configurations d'une instance.
//!
//! Une sauvegarde est une archive zip avec un manifeste `eclat-backup.json`.
//! Toute archive sans ce manifeste est refusée : elle pourrait écraser des
//! fichiers qui n'appartiennent pas à Éclat Launcher.

pub mod model;
pub mod transfer;

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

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
    if !instance.is_dir() {
        return Err(EclatError::NotFound(
            "Cette instance n'existe pas encore. Lance le jeu une première fois.".to_string(),
        ));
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
        if root.is_dir() {
            entries.push((folder.to_string(), true));
            walk(&root, folder, &mut entries)?;
        }
    }
    for file in TARGET_FILES {
        let path = instance.join(file);
        if path.is_file() {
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
            backups.push(BackupInfo {
                id: file_name.trim_end_matches(".zip").to_string(),
                profile_id: if manifest.profile_id.is_empty() {
                    profile_id.clone()
                } else {
                    manifest.profile_id
                },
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

fn read_manifest(path: &Path) -> Result<BackupManifest, EclatError> {
    let file = File::open(path).map_err(|error| io_error("Sauvegarde non lue", error))?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|error| zip_error("Zip illisible", error))?;
    let mut entry = archive.by_name(MANIFEST_NAME).map_err(|_| {
        EclatError::Validation("Ce fichier n'est pas une sauvegarde Éclat.".to_string())
    })?;
    let mut content = String::new();
    entry
        .read_to_string(&mut content)
        .map_err(|error| io_error("Manifeste illisible", error))?;
    drop(entry);

    let manifest: BackupManifest = serde_json::from_str(&content).map_err(|_| {
        EclatError::Validation("Le manifeste de la sauvegarde est invalide.".to_string())
    })?;
    if manifest.app != APP_TAG {
        return Err(EclatError::Validation(
            "Ce fichier n'est pas une sauvegarde Éclat.".to_string(),
        ));
    }
    if manifest.format > FORMAT_VERSION {
        return Err(EclatError::Validation(
            "Cette sauvegarde vient d'une version plus récente d'Éclat Launcher.".to_string(),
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

    let safety_backup_id = match create_backup(paths, profile, BackupKind::BeforeRestore) {
        Ok(info) => Some(info.id),
        // An empty instance has nothing to protect. Every other failure aborts
        // the restore, because the current files could be lost.
        Err(EclatError::Validation(_)) => None,
        Err(error) => {
            return Err(EclatError::Internal(format!(
                "La sauvegarde de sécurité a échoué, restauration annulée : {error}"
            )))
        }
    };

    let instance = paths.instance_dir(&profile.id)?;
    std::fs::create_dir_all(&instance)?;

    let file = File::open(&archive_path).map_err(|error| io_error("Sauvegarde non lue", error))?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|error| zip_error("Zip illisible", error))?;

    let mut restored_files = 0usize;
    let mut restored_dirs = BTreeSet::new();

    for index in 0..archive.len() {
        let mut entry = archive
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
        let destination = instance.join(&relative);
        if !destination.starts_with(&instance) {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        }

        if entry.is_dir() {
            std::fs::create_dir_all(&destination)?;
            restored_dirs.insert(destination);
            continue;
        }

        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut target =
            File::create(&destination).map_err(|error| io_error("Fichier non restauré", error))?;
        std::io::copy(&mut entry, &mut target)
            .map_err(|error| io_error("Fichier non restauré", error))?;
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
    let path = directory.join(format!("{backup_id}.zip"));
    if !path.is_file() {
        return Err(EclatError::NotFound(
            "Cette sauvegarde n'existe pas.".to_string(),
        ));
    }
    std::fs::remove_file(&path)?;
    let empty = std::fs::read_dir(&directory)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false);
    if empty {
        let _ = std::fs::remove_dir(&directory);
    }
    Ok(())
}
