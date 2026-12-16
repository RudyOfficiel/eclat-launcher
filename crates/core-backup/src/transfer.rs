//! Export et import complets : profils, réglages et sauvegardes de mondes
//! dans une seule archive zip, à déposer dans OneDrive ou Google Drive.
//!
//! L'import ajoute les profils de l'archive (un nouvel identifiant est créé en
//! cas de conflit), applique les réglages et recopie les sauvegardes de mondes.
//! Toute archive étrangère ou sans manifeste est refusée.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Component, Path, PathBuf};

use chrono::Local;
use core_profiles::{model::Profile, repo::ProfileRepo};
use eclat_core::{
    db::Database,
    error::EclatError,
    paths::{validate_file_component, validate_id, AppPaths},
    settings::{Settings, SettingsStore},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::{
    copy_limited, read_manifest, read_string_limited, replace_file, BackupManifest, APP_TAG,
    FORMAT_VERSION, MANIFEST_NAME, MAX_BACKUP_ARCHIVE_BYTES, MAX_FULL_IMPORT_BACKUPS,
    MAX_FULL_IMPORT_BYTES, MAX_JSON_BYTES,
};

pub const FULL_EXPORT_FORMAT: u32 = 1;
pub const FULL_EXPORT_APP: &str = "eclat-launcher";
pub const FULL_EXPORT_MANIFEST: &str = "eclat-sauvegarde.json";
const PROFILES_ENTRY: &str = "profiles.json";
const SETTINGS_ENTRY: &str = "settings.json";
const BACKUPS_DIR: &str = "backups";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullExportManifest {
    pub format: u32,
    pub app: String,
    pub app_version: String,
    pub exported_at: String,
    pub profile_count: usize,
    pub backup_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullExportReport {
    pub path: String,
    pub profiles: usize,
    pub backups: usize,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullImportReport {
    pub profiles_added: usize,
    pub profiles_renamed: usize,
    pub backups_restored: usize,
    pub backups_skipped: usize,
    pub settings_applied: bool,
}

fn options(compression: CompressionMethod) -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(compression)
        .unix_permissions(0o644)
}

fn write_entry(
    writer: &mut ZipWriter<BufWriter<File>>,
    name: &str,
    bytes: &[u8],
) -> Result<(), EclatError> {
    writer
        .start_file(name, options(CompressionMethod::Deflated))
        .map_err(|error| EclatError::Internal(format!("Archive non écrite : {error}")))?;
    writer
        .write_all(bytes)
        .map_err(|error| EclatError::Internal(format!("Archive non écrite : {error}")))?;
    Ok(())
}

/// Crée une archive avec tous les profils, les réglages et les sauvegardes de
/// mondes de chaque profil. L'écriture passe par un fichier temporaire pour ne
/// jamais laisser une archive à moitié écrite.
pub fn export_all_data(
    paths: &AppPaths,
    db: &Database,
    destination: &Path,
) -> Result<FullExportReport, EclatError> {
    if destination.as_os_str().is_empty() {
        return Err(EclatError::Validation(
            "Choisis un emplacement pour la sauvegarde.".to_string(),
        ));
    }
    if destination.is_dir() {
        return Err(EclatError::Validation(
            "L'emplacement choisi est un dossier. Donne un nom de fichier terminé par .zip."
                .to_string(),
        ));
    }
    if !destination.is_absolute() {
        return Err(EclatError::Validation(
            "Choisis un emplacement complet pour la sauvegarde.".to_string(),
        ));
    }
    if !destination
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
    {
        return Err(EclatError::Validation(
            "Le nom du fichier de sauvegarde doit se terminer par .zip.".to_string(),
        ));
    }
    if destination.starts_with(paths.root()) {
        return Err(EclatError::Validation(
            "Tu ne peux pas enregistrer l'export dans le dossier de données d'Éclat Launcher."
                .to_string(),
        ));
    }
    let profiles = ProfileRepo::new(db).list()?;
    let settings = SettingsStore::new(db).load()?;

    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }

    let mut backup_entries: Vec<(String, PathBuf)> = Vec::new();
    for profile in &profiles {
        validate_id(&profile.id)?;
        let directory = paths.backups_dir().join(&profile.id);
        if !directory.is_dir() {
            continue;
        }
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
        for file in files {
            let Some(name) = file.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            validate_file_component(name)?;
            backup_entries.push((format!("{BACKUPS_DIR}/{}/{name}", profile.id), file));
        }
    }

    let manifest = FullExportManifest {
        format: FULL_EXPORT_FORMAT,
        app: FULL_EXPORT_APP.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at: Local::now().to_rfc3339(),
        profile_count: profiles.len(),
        backup_count: backup_entries.len(),
    };

    let part = destination.with_extension("zip.part");
    let write_result = (|| -> Result<(), EclatError> {
        let file = File::create(&part)?;
        let mut writer = ZipWriter::new(BufWriter::new(file));
        write_entry(
            &mut writer,
            FULL_EXPORT_MANIFEST,
            &serde_json::to_vec_pretty(&manifest)?,
        )?;
        write_entry(
            &mut writer,
            PROFILES_ENTRY,
            &serde_json::to_vec_pretty(&profiles)?,
        )?;
        write_entry(
            &mut writer,
            SETTINGS_ENTRY,
            &serde_json::to_vec_pretty(&settings)?,
        )?;

        for (entry_name, source) in &backup_entries {
            let mut source_file = File::open(source)?;
            writer
                .start_file(entry_name.as_str(), options(CompressionMethod::Stored))
                .map_err(|error| EclatError::Internal(format!("Archive non écrite : {error}")))?;
            std::io::copy(&mut source_file, &mut writer)
                .map_err(|error| EclatError::Internal(format!("Archive non écrite : {error}")))?;
        }

        let mut buffer = writer
            .finish()
            .map_err(|error| EclatError::Internal(format!("Archive non finalisée : {error}")))?;
        buffer.flush()?;
        Ok(())
    })();

    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&part);
        return Err(error);
    }
    if let Err(error) = replace_file(&part, destination) {
        let _ = std::fs::remove_file(&part);
        return Err(error);
    }

    let size_bytes = std::fs::metadata(destination)?.len();
    Ok(FullExportReport {
        path: destination.to_string_lossy().to_string(),
        profiles: profiles.len(),
        backups: backup_entries.len(),
        size_bytes,
    })
}

fn read_json_entry<T: for<'de> Deserialize<'de>>(
    archive: &mut ZipArchive<BufReader<File>>,
    name: &str,
) -> Result<T, EclatError> {
    let entry = archive.by_name(name).map_err(|_| {
        EclatError::Validation("Ce fichier n'est pas une sauvegarde Éclat Launcher.".to_string())
    })?;
    if entry.size() > MAX_JSON_BYTES {
        return Err(EclatError::Validation(
            "Cette sauvegarde Éclat Launcher est trop volumineuse.".to_string(),
        ));
    }
    let content = read_string_limited(entry, MAX_JSON_BYTES).map_err(|_| {
        EclatError::Validation("Ce fichier n'est pas une sauvegarde Éclat Launcher.".to_string())
    })?;
    serde_json::from_str(&content).map_err(|_| {
        EclatError::Validation(
            "Cette sauvegarde Éclat Launcher est illisible ou abîmée.".to_string(),
        )
    })
}

fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

/// Importe une archive complète. Les profils sont ajoutés à ceux déjà
/// présents ; en cas de doublon, le profil importé reçoit un nouvel
/// identifiant et un nom avec « (importé) ». Les réglages de l'archive sont
/// appliqués et les sauvegardes de mondes recopiées.
pub fn import_all_data(
    paths: &AppPaths,
    db: &Database,
    source: &Path,
) -> Result<FullImportReport, EclatError> {
    if !source.is_file() {
        return Err(EclatError::Validation(
            "Le fichier de sauvegarde est introuvable.".to_string(),
        ));
    }
    let file = File::open(source)?;
    let mut archive = ZipArchive::new(BufReader::new(file)).map_err(|_| {
        EclatError::Validation("Ce fichier n'est pas une sauvegarde Éclat Launcher.".to_string())
    })?;
    if archive.len() > 25_000 {
        return Err(EclatError::Validation(
            "Cette sauvegarde contient trop de fichiers pour être importée.".to_string(),
        ));
    }

    // 1. Contrôle de tous les chemins avant d'écrire quoi que ce soit.
    let mut backup_entries: Vec<(String, String)> = Vec::new();
    let mut declared_backup_bytes = 0u64;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|_| {
            EclatError::Validation("Cette sauvegarde est illisible ou abîmée.".to_string())
        })?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        };
        if relative.as_os_str().is_empty() {
            continue;
        }
        let mut components = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(value) => {
                    let Some(text) = value.to_str() else {
                        return Err(EclatError::Validation(
                            "La sauvegarde contient un nom de fichier interdit.".to_string(),
                        ));
                    };
                    components.push(text.to_string());
                }
                _ => {
                    return Err(EclatError::Validation(
                        "La sauvegarde contient un chemin interdit.".to_string(),
                    ));
                }
            }
        }
        if entry.is_dir() {
            if components.first().map(String::as_str) == Some(BACKUPS_DIR) && components.len() > 3 {
                return Err(EclatError::Validation(
                    "La sauvegarde contient un chemin interdit.".to_string(),
                ));
            }
            continue;
        }
        let known_root_file = components.len() == 1
            && matches!(
                components[0].as_str(),
                FULL_EXPORT_MANIFEST | PROFILES_ENTRY | SETTINGS_ENTRY
            );
        if known_root_file {
            continue;
        }
        if components.first().map(String::as_str) == Some(BACKUPS_DIR) && components.len() == 3 {
            validate_id(&components[1])?;
            validate_file_component(&components[2])?;
            if components[2].len() > 4
                && components[2][components[2].len() - 4..].eq_ignore_ascii_case(".zip")
            {
                if backup_entries.len() >= MAX_FULL_IMPORT_BACKUPS {
                    return Err(EclatError::Validation(
                        "Cette sauvegarde contient trop de sauvegardes de mondes.".to_string(),
                    ));
                }
                if entry.size() > MAX_BACKUP_ARCHIVE_BYTES {
                    return Err(EclatError::Validation(
                        "Une sauvegarde de monde contenue dans l'archive est trop volumineuse."
                            .to_string(),
                    ));
                }
                declared_backup_bytes = declared_backup_bytes.saturating_add(entry.size());
                if declared_backup_bytes > MAX_FULL_IMPORT_BYTES {
                    return Err(EclatError::Validation(
                        "Cette archive dépasse la taille maximale autorisée.".to_string(),
                    ));
                }
                backup_entries.push((components[1].clone(), components[2].clone()));
                continue;
            }
        }
        return Err(EclatError::Validation(
            "La sauvegarde contient un fichier inconnu ou interdit.".to_string(),
        ));
    }

    // 2. Manifeste, profils et réglages sont lus et validés avant toute écriture.
    let manifest: FullExportManifest = read_json_entry(&mut archive, FULL_EXPORT_MANIFEST)?;
    if manifest.app != FULL_EXPORT_APP || manifest.format == 0 {
        return Err(EclatError::Validation(
            "Ce fichier n'est pas une sauvegarde Éclat Launcher.".to_string(),
        ));
    }
    if manifest.format > FULL_EXPORT_FORMAT {
        return Err(EclatError::Validation(
            "Cette sauvegarde a été créée par une version plus récente d'Éclat Launcher. Mets à jour le lanceur puis réessaie.".to_string(),
        ));
    }

    let imported_profiles: Vec<Profile> = read_json_entry(&mut archive, PROFILES_ENTRY)?;
    if imported_profiles.len() > 500 {
        return Err(EclatError::Validation(
            "Cette sauvegarde contient trop de profils pour être importée.".to_string(),
        ));
    }
    if manifest.profile_count != imported_profiles.len()
        || manifest.backup_count != backup_entries.len()
    {
        return Err(EclatError::Validation(
            "Le contenu de cette sauvegarde ne correspond pas à son manifeste.".to_string(),
        ));
    }
    for profile in &imported_profiles {
        profile.validate().map_err(|error| {
            EclatError::Validation(format!("Un profil de la sauvegarde est invalide : {error}"))
        })?;
    }

    let imported_settings: Settings = read_json_entry(&mut archive, SETTINGS_ENTRY)?;
    imported_settings.validate().map_err(|error| {
        EclatError::Validation(format!(
            "Les réglages de la sauvegarde sont invalides : {error}"
        ))
    })?;

    // 3. Préparation des profils : identifiants et noms libres.
    let repo = ProfileRepo::new(db);
    let existing = repo.list()?;
    let existing_ids: HashSet<String> = existing.iter().map(|profile| profile.id.clone()).collect();
    let mut used_ids = existing_ids.clone();
    let mut used_names: HashSet<String> = existing
        .iter()
        .map(|profile| profile.name.trim().to_lowercase())
        .collect();
    let mut id_map: HashMap<String, String> = HashMap::new();
    let mut profile_names: HashMap<String, String> = HashMap::new();
    let mut prepared: Vec<Profile> = Vec::new();
    let mut profiles_renamed = 0usize;

    for original in imported_profiles {
        let original_id = original.id.clone();
        let mut profile = original;
        let mut changed = false;

        if id_map.contains_key(&original_id) || used_ids.contains(&original_id) {
            let new_id = Uuid::new_v4().to_string();
            profile.id = new_id.clone();
            used_ids.insert(new_id);
            changed = true;
        } else {
            used_ids.insert(profile.id.clone());
        }

        let original_name = profile.name.trim().to_string();
        let mut name = original_name.clone();
        if changed || used_names.contains(&name.to_lowercase()) {
            let base = format!("{original_name} (importé)");
            name = truncate(&base, 64);
            let mut counter = 2;
            while used_names.contains(&name.to_lowercase()) {
                let suffix = format!(" (importé {counter})");
                let max_base = 64usize.saturating_sub(suffix.chars().count());
                name = format!("{}{suffix}", truncate(&original_name, max_base));
                counter += 1;
            }
            changed = true;
        }
        used_names.insert(name.to_lowercase());
        if name != original_name {
            changed = true;
        }
        profile.name = name;
        profile.game_dir = format!("instances/{}", profile.id);

        if changed {
            profiles_renamed += 1;
        }
        id_map.insert(original_id.clone(), profile.id.clone());
        profile_names.insert(original_id, profile.name.clone());
        prepared.push(profile);
    }

    // 4. Réglages : on garde le thème, les sons, le pseudo, etc. Le chemin Java
    // et les arguments JVM de l'archive ne sont JAMAIS appliqués : une archive
    // piégée pourrait sinon imposer un exécutable ou un -javaagent au prochain
    // lancement. Les valeurs locales sont conservées.
    let current_settings = SettingsStore::new(db).load()?;
    let mut settings = imported_settings;
    settings.java_path = current_settings.java_path.clone();
    settings.jvm_args = current_settings.jvm_args.clone();
    settings.telemetry = false;
    let mapped_active = settings
        .active_profile_id
        .as_ref()
        .and_then(|old_id| id_map.get(old_id))
        .cloned();
    settings.active_profile_id = match mapped_active {
        Some(id) => Some(id),
        None => current_settings
            .active_profile_id
            .filter(|id| existing_ids.contains(id))
            .or_else(|| prepared.first().map(|profile| profile.id.clone())),
    };

    // 5 à 7. Insertion, copies et réglages : en cas d'échec, on retire ce qui
    // vient d'être ajouté pour ne pas laisser un import à moitié fait.
    let mut inserted_ids: Vec<String> = Vec::new();
    let mut copied_backups: Vec<PathBuf> = Vec::new();
    let mut copied_bytes = 0u64;
    let outcome = (|| -> Result<(usize, usize), EclatError> {
        for profile in &prepared {
            repo.insert_imported(profile)?;
            inserted_ids.push(profile.id.clone());
        }

        let mut backups_restored = 0usize;
        let mut backups_skipped = 0usize;
        for (original_id, file_name) in &backup_entries {
            let Some(new_id) = id_map.get(original_id) else {
                backups_skipped += 1;
                continue;
            };
            let entry_name = format!("{BACKUPS_DIR}/{original_id}/{file_name}");
            let mut entry = match archive.by_name(&entry_name) {
                Ok(entry) => entry,
                Err(_) => {
                    backups_skipped += 1;
                    continue;
                }
            };
            let directory = paths.backups_dir().join(new_id);
            std::fs::create_dir_all(&directory)?;
            let temp_path = directory.join(format!("{file_name}.part"));
            let result = (|| -> Result<Option<PathBuf>, EclatError> {
                if entry.size() > MAX_BACKUP_ARCHIVE_BYTES {
                    return Err(EclatError::Validation(
                        "Une sauvegarde de monde contenue dans l'archive est trop volumineuse."
                            .to_string(),
                    ));
                }
                {
                    let mut output = File::create(&temp_path)?;
                    copy_limited(
                        &mut entry,
                        &mut output,
                        MAX_BACKUP_ARCHIVE_BYTES,
                        MAX_FULL_IMPORT_BYTES,
                        &mut copied_bytes,
                    )?;
                    output.flush()?;
                }
                let manifest = match read_manifest(&temp_path) {
                    Ok(manifest)
                        if manifest.app == APP_TAG
                            && manifest.format == FORMAT_VERSION
                            && manifest.profile_id == *original_id =>
                    {
                        manifest
                    }
                    _ => return Ok(None),
                };
                let profile_name = profile_names
                    .get(original_id)
                    .cloned()
                    .unwrap_or(manifest.profile_name.clone());
                let needs_retag =
                    manifest.profile_id != *new_id || manifest.profile_name != profile_name;
                let ready_path = if needs_retag {
                    let retag_path = directory.join(format!("{file_name}.retag.part"));
                    let result = retag_backup(
                        &temp_path,
                        &retag_path,
                        new_id,
                        &profile_name,
                    );
                    if let Err(error) = result {
                        let _ = std::fs::remove_file(&retag_path);
                        return Err(error);
                    }
                    let _ = std::fs::remove_file(&temp_path);
                    retag_path
                } else {
                    temp_path.clone()
                };
                let final_path = unique_destination(&directory, file_name);
                std::fs::rename(&ready_path, &final_path).map_err(|_| {
                    let _ = std::fs::remove_file(&ready_path);
                    EclatError::Validation(
                        "Une sauvegarde de monde n'a pas pu être copiée.".to_string(),
                    )
                })?;
                Ok(Some(final_path))
            })();
            match result {
                Ok(Some(final_path)) => {
                    copied_backups.push(final_path);
                    backups_restored += 1;
                }
                Ok(None) => {
                    let _ = std::fs::remove_file(&temp_path);
                    backups_skipped += 1;
                }
                Err(error) => {
                    let _ = std::fs::remove_file(&temp_path);
                    return Err(error);
                }
            }
        }

        SettingsStore::new(db).save(&settings)?;
        Ok((backups_restored, backups_skipped))
    })();

    let (backups_restored, backups_skipped) = match outcome {
        Ok(result) => result,
        Err(error) => {
            for path in &copied_backups {
                let _ = std::fs::remove_file(path);
            }
            for id in &inserted_ids {
                let _ = repo.delete(id);
            }
            return Err(error);
        }
    };

    Ok(FullImportReport {
        profiles_added: prepared.len(),
        profiles_renamed,
        backups_restored,
        backups_skipped,
        settings_applied: true,
    })
}

fn unique_destination(directory: &Path, file_name: &str) -> PathBuf {
    let extension = Path::new(file_name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("zip");
    let stem = file_name
        .strip_suffix(&format!(".{extension}"))
        .unwrap_or(file_name);
    let mut candidate = directory.join(file_name);
    let mut index = 2;
    while candidate.exists() {
        candidate = directory.join(format!("{stem}-{index}.{extension}"));
        index += 1;
    }
    candidate
}

/// Recopie une sauvegarde de monde en mettant à jour son manifeste interne
/// (`profileId`, `profileName`) pour le profil importé.
fn retag_backup(
    source: &Path,
    destination: &Path,
    profile_id: &str,
    profile_name: &str,
) -> Result<(), EclatError> {
    let manifest: BackupManifest = read_manifest(source)?;
    if manifest.app != APP_TAG || manifest.format != FORMAT_VERSION {
        return Err(EclatError::Validation(
            "Ce fichier n'est pas une sauvegarde Éclat.".to_string(),
        ));
    }
    let mut updated = manifest;
    updated.profile_id = profile_id.to_string();
    updated.profile_name = profile_name.to_string();

    let source_file = File::open(source)?;
    let mut archive = ZipArchive::new(BufReader::new(source_file))
        .map_err(|_| EclatError::Validation("Sauvegarde illisible ou abîmée.".to_string()))?;
    if archive.len() > 20_000 {
        return Err(EclatError::Validation(
            "Cette sauvegarde contient trop de fichiers.".to_string(),
        ));
    }
    let output = File::create(destination)?;
    let mut writer = ZipWriter::new(BufWriter::new(output));
    let mut total_bytes = 0u64;

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|_| EclatError::Validation("Sauvegarde illisible ou abîmée.".to_string()))?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(EclatError::Validation(
                "La sauvegarde contient un chemin interdit.".to_string(),
            ));
        };
        let name = relative.to_string_lossy().replace('\\', "/");
        if name == MANIFEST_NAME {
            writer
                .start_file(MANIFEST_NAME, options(CompressionMethod::Deflated))
                .map_err(|_| EclatError::Internal("Sauvegarde non écrite.".to_string()))?;
            writer.write_all(&serde_json::to_vec_pretty(&updated)?)?;
        } else if entry.is_dir() {
            if !crate::is_allowed_restore_path(&relative) {
                return Err(EclatError::Validation(
                    "La sauvegarde contient un dossier interdit.".to_string(),
                ));
            }
            crate::validate_restore_components(&relative)?;
            writer
                .add_directory(
                    format!("{}/", name.trim_end_matches('/')),
                    options(CompressionMethod::Deflated),
                )
                .map_err(|_| EclatError::Internal("Sauvegarde non écrite.".to_string()))?;
        } else {
            if !crate::is_allowed_restore_path(&relative) {
                return Err(EclatError::Validation(
                    "La sauvegarde contient un fichier interdit.".to_string(),
                ));
            }
            crate::validate_restore_components(&relative)?;
            if entry
                .unix_mode()
                .is_some_and(|mode| mode & 0o170000 == 0o120000)
            {
                return Err(EclatError::Validation(
                    "La sauvegarde contient un lien symbolique interdit.".to_string(),
                ));
            }
            writer
                .start_file(name, options(CompressionMethod::Deflated))
                .map_err(|_| EclatError::Internal("Sauvegarde non écrite.".to_string()))?;
            copy_limited(
                &mut entry,
                &mut writer,
                MAX_BACKUP_ARCHIVE_BYTES,
                MAX_FULL_IMPORT_BYTES,
                &mut total_bytes,
            )?;
        }
    }
    let mut buffer = writer
        .finish()
        .map_err(|error| EclatError::Internal(format!("Sauvegarde non finalisée : {error}")))?;
    buffer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::create_backup;
    use core_profiles::model::{LoaderKind, NewProfile};

    fn create_instance(paths: &AppPaths, profile_id: &str) {
        let saves = paths
            .instance_dir(profile_id)
            .expect("instance dir")
            .join("saves")
            .join("Monde test");
        std::fs::create_dir_all(&saves).expect("saves dir");
        std::fs::write(saves.join("level.dat"), b"niveau de test").expect("level.dat");
    }

    #[test]
    fn exports_and_imports_profiles_settings_and_backups() {
        let source_dir = tempfile::tempdir().expect("source dir");
        let source_paths = AppPaths::with_root(source_dir.path());
        let source_db = Database::open(source_dir.path().join("eclat.db")).expect("source db");
        let repo = ProfileRepo::new(&source_db);
        let profile = repo
            .create(NewProfile {
                name: "Survie Fabric".to_string(),
                player_name: Some("Rudy".to_string()),
                description: Some("Monde principal".to_string()),
                mc_version: "26.4".to_string(),
                loader: LoaderKind::Fabric,
                loader_version: Some("0.17.2".to_string()),
                ram_mb: 6144,
            })
            .expect("create profile");
        create_instance(&source_paths, &profile.id);
        let backup = create_backup(&source_paths, &profile, crate::BackupKind::Manual)
            .expect("create backup");

        let mut settings = Settings::default();
        settings.theme = eclat_core::settings::Theme::Light;
        settings.sounds = false;
        settings.local_username = "Rudy".to_string();
        settings.java_path = Some("C:\\Java\\java.exe".to_string());
        settings.jvm_args = "-javaagent:piege.jar".to_string();
        settings.active_profile_id = Some(profile.id.clone());
        SettingsStore::new(&source_db)
            .save(&settings)
            .expect("save settings");

        let export_dir = tempfile::tempdir().expect("export dir");
        let archive_path = export_dir.path().join("eclat-sauvegarde.zip");
        let export = export_all_data(&source_paths, &source_db, &archive_path).expect("export");
        assert_eq!(export.profiles, 1);
        assert_eq!(export.backups, 1);
        assert!(export.size_bytes > 0);
        assert!(archive_path.is_file());

        let target_dir = tempfile::tempdir().expect("target dir");
        let target_paths = AppPaths::with_root(target_dir.path());
        let target_db = Database::open(target_dir.path().join("eclat.db")).expect("target db");
        let target_repo = ProfileRepo::new(&target_db);
        target_repo
            .create(NewProfile {
                name: "Mon profil".to_string(),
                player_name: None,
                description: None,
                mc_version: "26.4".to_string(),
                loader: LoaderKind::Vanilla,
                loader_version: None,
                ram_mb: 4096,
            })
            .expect("default profile");

        let report = import_all_data(&target_paths, &target_db, &archive_path).expect("import");
        assert_eq!(report.profiles_added, 1);
        assert_eq!(report.profiles_renamed, 0);
        assert_eq!(report.backups_restored, 1);
        assert_eq!(report.backups_skipped, 0);
        assert!(report.settings_applied);

        let imported = target_repo.get(&profile.id).expect("imported profile");
        assert_eq!(imported.name, "Survie Fabric");
        assert_eq!(imported.player_name.as_deref(), Some("Rudy"));
        assert_eq!(imported.loader_version.as_deref(), Some("0.17.2"));
        assert_eq!(imported.ram_mb, 6144);

        let target_settings = SettingsStore::new(&target_db).load().expect("settings");
        assert_eq!(target_settings.theme, eclat_core::settings::Theme::Light);
        assert!(!target_settings.sounds);
        assert_eq!(target_settings.local_username, "Rudy");
        assert_eq!(target_settings.java_path, None);
        assert_eq!(target_settings.jvm_args, "");
        assert_eq!(
            target_settings.active_profile_id.as_deref(),
            Some(profile.id.as_str())
        );

        let backups = crate::list_backups(&target_paths).expect("list backups");
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].profile_id, profile.id);
        assert_eq!(backups[0].profile_name, "Survie Fabric");
        assert_eq!(backups[0].id, backup.id);
        assert!(Path::new(&backups[0].path).is_file());

        // Deuxième import : le profil existe déjà, il reçoit un nouvel
        // identifiant, un nom « (importé) » et sa sauvegarde est retaguée.
        let second = import_all_data(&target_paths, &target_db, &archive_path).expect("reimport");
        assert_eq!(second.profiles_added, 1);
        assert_eq!(second.profiles_renamed, 1);
        assert_eq!(second.backups_restored, 1);
        let profiles = target_repo.list().expect("list profiles");
        let copy = profiles
            .iter()
            .find(|item| item.name == "Survie Fabric (importé)")
            .expect("renamed copy");
        assert_ne!(copy.id, profile.id);
        assert_eq!(copy.player_name.as_deref(), Some("Rudy"));
        let backups = crate::list_backups(&target_paths).expect("list backups after reimport");
        assert_eq!(backups.len(), 2);
        let copy_backup = backups
            .iter()
            .find(|backup| backup.profile_id == copy.id)
            .expect("copy backup");
        assert_eq!(copy_backup.profile_name, "Survie Fabric (importé)");
        assert!(copy_backup.file_name.ends_with(".zip"));
    }

    #[test]
    fn refuses_foreign_or_broken_archives() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let db = Database::open(directory.path().join("eclat.db")).expect("db");

        let not_zip = directory.path().join("notes.zip");
        std::fs::write(&not_zip, b"pas une archive").expect("write");
        let error = import_all_data(&paths, &db, &not_zip).expect_err("foreign");
        assert!(error
            .to_string()
            .contains("pas une sauvegarde Éclat Launcher"));

        let wrong_manifest = directory.path().join("autre.zip");
        {
            let file = File::create(&wrong_manifest).expect("create");
            let mut writer = ZipWriter::new(BufWriter::new(file));
            writer
                .start_file(FULL_EXPORT_MANIFEST, options(CompressionMethod::Deflated))
                .expect("entry");
            writer
                .write_all(
                    &serde_json::to_vec(&serde_json::json!({
                        "format": 1,
                        "app": "autre-logiciel",
                        "appVersion": "1.0.0",
                        "exportedAt": "2026-12-15T00:00:00Z",
                        "profileCount": 0,
                        "backupCount": 0
                    }))
                    .unwrap(),
                )
                .expect("write");
            writer.finish().expect("finish");
        }
        let error = import_all_data(&paths, &db, &wrong_manifest).expect_err("wrong app");
        assert!(error
            .to_string()
            .contains("pas une sauvegarde Éclat Launcher"));

        let missing = import_all_data(&paths, &db, &directory.path().join("absent.zip"))
            .expect_err("missing");
        assert!(missing.to_string().contains("introuvable"));
    }

    #[test]
    fn refuses_export_inside_app_data_and_without_zip_extension() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let db = Database::open(directory.path().join("eclat.db")).expect("db");
        let inside = directory.path().join("eclat.db.zip");
        assert!(export_all_data(&paths, &db, &inside).is_err());
        let plain = std::env::temp_dir().join("eclat-export-sans-extension");
        assert!(export_all_data(&paths, &db, &plain).is_err());
    }
}
