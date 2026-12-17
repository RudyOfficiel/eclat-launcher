use core_backup::{
    self as backups, BackupInfo, BackupKind, FullExportReport, FullImportReport, RestoreReport,
};
use core_profiles::repo::ProfileRepo;
use eclat_core::error::{CommandError, EclatError};
use eclat_core::settings::SettingsStore;
use std::path::PathBuf;
use tauri::State;

use crate::state::AppState;

fn interrupted() -> CommandError {
    CommandError::from(EclatError::Internal(
        "L'opération a été interrompue. Réessaie.".to_string(),
    ))
}

#[tauri::command]
pub async fn list_backups(state: State<'_, AppState>) -> Result<Vec<BackupInfo>, CommandError> {
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || backups::list_backups(&paths))
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn create_backup(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<BackupInfo, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let profile = ProfileRepo::new(&db).get(&profile_id)?;
        backups::create_backup(&paths, &profile, BackupKind::Manual)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

/// Crée une sauvegarde automatique si l'option est active, qu'une partie n'est
/// pas en cours et que la dernière sauvegarde automatique date de plus de
/// 24 h. Les sauvegardes automatiques au-delà des cinq plus récentes sont
/// supprimées. Renvoie `None` quand rien n'est fait.
#[tauri::command]
pub async fn auto_backup_if_due(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Option<BackupInfo>, CommandError> {
    let settings = SettingsStore::new(&state.db)
        .load()
        .map_err(CommandError::from)?;
    if !settings.auto_backup_enabled {
        return Ok(None);
    }
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    if state.jobs.has_active_for_profile(&profile_id) {
        return Ok(None);
    }
    if core_stats::profile_has_running_session(&state.db, &profile_id)
        .map_err(CommandError::from)?
    {
        // Une partie tourne encore (même lancée par une autre instance du
        // launcher) : les fichiers du monde ne sont pas stables.
        return Ok(None);
    }
    let instance = state
        .paths
        .instance_dir(&profile_id)
        .map_err(CommandError::from)?;
    let has_world = std::fs::read_dir(instance.join("saves"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .any(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        })
        .unwrap_or(false);
    if !has_world {
        return Ok(None);
    }
    let existing = backups::list_backups(&state.paths).map_err(CommandError::from)?;
    if !backups::auto_backup_due_now(&existing, &profile_id) {
        return Ok(None);
    }
    let _guard = match state.try_data_lock() {
        Ok(guard) => guard,
        Err(_) => return Ok(None),
    };
    if state.jobs.has_active_for_profile(&profile_id) {
        return Ok(None);
    }
    let paths = state.paths.clone();
    let db = state.db.clone();
    let profile_id_for_task = profile_id.clone();
    let created =
        tauri::async_runtime::spawn_blocking(move || -> Result<Option<BackupInfo>, EclatError> {
            let profile = ProfileRepo::new(&db).get(&profile_id_for_task)?;
            let existing = backups::list_backups(&paths)?;
            // Une autre opération a pu créer une sauvegarde avant le verrou.
            if !backups::auto_backup_due_now(&existing, &profile_id_for_task) {
                return Ok(None);
            }
            let created = backups::create_backup(&paths, &profile, BackupKind::Automatic)?;
            let mut after = backups::list_backups(&paths).unwrap_or_else(|_| {
                let mut list = existing;
                list.push(created.clone());
                list
            });
            if !after.iter().any(|backup| backup.id == created.id) {
                after.push(created.clone());
            }
            for old in backups::automatic_backups_to_prune(&after, &profile_id_for_task) {
                let _ = backups::delete_backup(&paths, &profile_id_for_task, &old.id);
            }
            Ok(Some(created))
        })
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)?;
    Ok(created)
}

#[tauri::command]
pub async fn restore_backup(
    state: State<'_, AppState>,
    profile_id: String,
    backup_id: String,
) -> Result<RestoreReport, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let profile = ProfileRepo::new(&db).get(&profile_id)?;
        backups::restore_backup(&paths, &profile, &backup_id)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn delete_backup(
    state: State<'_, AppState>,
    profile_id: String,
    backup_id: String,
) -> Result<(), CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        backups::delete_backup(&paths, &profile_id, &backup_id)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

/// Exporte profils, réglages et sauvegardes de mondes dans une seule archive.
#[tauri::command]
pub async fn export_all_data(
    state: State<'_, AppState>,
    destination: String,
) -> Result<FullExportReport, CommandError> {
    state.ensure_no_active_jobs().map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        backups::export_all_data(&paths, &db, &PathBuf::from(destination))
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

/// Importe une archive complète créée par l'export de tous les profils.
#[tauri::command]
pub async fn import_all_data(
    state: State<'_, AppState>,
    archive_path: String,
) -> Result<FullImportReport, CommandError> {
    state.ensure_no_active_jobs().map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        backups::import_all_data(&paths, &db, &PathBuf::from(archive_path))
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}
