use core_backup::{self as backups, BackupInfo, BackupKind, RestoreReport};
use core_profiles::repo::ProfileRepo;
use eclat_core::error::CommandError;
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> Result<Vec<BackupInfo>, CommandError> {
    backups::list_backups(&state.paths).map_err(CommandError::from)
}

#[tauri::command]
pub fn create_backup(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<BackupInfo, CommandError> {
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    backups::create_backup(&state.paths, &profile, BackupKind::Manual).map_err(CommandError::from)
}

#[tauri::command]
pub fn restore_backup(
    state: State<'_, AppState>,
    profile_id: String,
    backup_id: String,
) -> Result<RestoreReport, CommandError> {
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    backups::restore_backup(&state.paths, &profile, &backup_id).map_err(CommandError::from)
}

#[tauri::command]
pub fn delete_backup(
    state: State<'_, AppState>,
    profile_id: String,
    backup_id: String,
) -> Result<(), CommandError> {
    backups::delete_backup(&state.paths, &profile_id, &backup_id).map_err(CommandError::from)
}
