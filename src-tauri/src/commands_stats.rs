use core_stats::{
    evaluate_badges, player_stats, BadgeSummary, BadgeUnlockedEvent, PlayerStats,
};
use eclat_core::{
    error::{CommandError, EclatError},
    settings::SettingsStore,
};
use tauri::{AppHandle, Emitter, State};

use crate::state::AppState;

fn interrupted() -> CommandError {
    CommandError::from(EclatError::Internal(
        "La lecture des statistiques a été interrompue. Réessaie.".to_string(),
    ))
}

#[tauri::command]
pub async fn get_player_stats(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<PlayerStats, CommandError> {
    let db = state.db.clone();
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || player_stats(&db, &paths, &profile_id))
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_badges(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<BadgeSummary, CommandError> {
    let db = state.db.clone();
    let paths = state.paths.clone();
    let stats_profile_id = profile_id.clone();
    let summary = tauri::async_runtime::spawn_blocking(move || {
        evaluate_badges(&db, &paths, &stats_profile_id)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)?;
    if !summary.newly_unlocked.is_empty() {
        let badges_enabled = SettingsStore::new(&state.db)
            .load()
            .map(|settings| settings.badges_enabled)
            .unwrap_or(true);
        if badges_enabled {
            let _ = app.emit(
                "badge://unlocked",
                BadgeUnlockedEvent {
                    profile_id,
                    badges: summary.newly_unlocked.clone(),
                },
            );
        }
    }
    Ok(summary)
}
