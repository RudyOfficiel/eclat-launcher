use std::time::Duration;

use core_profiles::repo::ProfileRepo;
use core_stats::{ServerInfo, ServerStatus, WorldInfo};
use eclat_core::{
    error::{CommandError, EclatError},
    settings::SettingsStore,
};
use tauri::State;

use crate::state::AppState;

/// Délai maximal pour interroger le serveur officiel (connexion et lecture).
const SERVER_STATUS_TIMEOUT: Duration = Duration::from_secs(4);

fn interrupted() -> CommandError {
    CommandError::from(EclatError::Internal(
        "La lecture des mondes et des serveurs a été interrompue. Réessaie.".to_string(),
    ))
}

#[tauri::command]
pub async fn list_worlds(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<WorldInfo>, CommandError> {
    let db = state.db.clone();
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let profile = ProfileRepo::new(&db).get(&profile_id)?;
        let fallback = SettingsStore::new(&db)
            .load()
            .map(|settings| settings.local_username)
            .unwrap_or_else(|_| "Joueur".to_string());
        core_stats::list_worlds(&paths, &profile, &fallback)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn list_servers(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<ServerInfo>, CommandError> {
    let db = state.db.clone();
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let profile = ProfileRepo::new(&db).get(&profile_id)?;
        if let Ok(instance_dir) = paths.instance_dir(&profile.id) {
            // Ajoute le serveur officiel à la liste Multijoueur dès l'ouverture
            // de l'onglet ; un fichier illisible ne bloque pas la liste.
            let _ = core_stats::ensure_default_server_in_instance(&instance_dir);
        }
        core_stats::list_servers(&db, &profile_id)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_default_server_status() -> Result<ServerStatus, CommandError> {
    tauri::async_runtime::spawn_blocking(|| {
        core_stats::query_server_status(core_stats::DEFAULT_SERVER_ADDRESS, SERVER_STATUS_TIMEOUT)
    })
    .await
    .map_err(|_| {
        CommandError::from(EclatError::Internal(
            "La vérification du serveur officiel a été interrompue. Réessaie.".to_string(),
        ))
    })?
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn add_server_favorite(
    state: State<'_, AppState>,
    profile_id: String,
    name: String,
    address: String,
) -> Result<ServerInfo, CommandError> {
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        core_stats::add_server_favorite(&db, &profile_id, &name, &address)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn remove_server_favorite(
    state: State<'_, AppState>,
    profile_id: String,
    address: String,
) -> Result<bool, CommandError> {
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        core_stats::remove_server_favorite(&db, &profile_id, &address)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}
