use core_backup::{
    self as backups, BackupInfo, BackupKind, FullExportReport, FullImportReport, RestoreReport,
};
use core_profiles::repo::ProfileRepo;
use eclat_core::error::{CommandError, EclatError};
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
