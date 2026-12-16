use core_mods::{
    install_mod as install_modrinth_mod, list_installed_mods as list_mods,
    remove_mod as remove_installed_mod, search_mods as search_modrinth, InstallReport,
    InstalledMod, ModSearchResult, ModrinthClient,
};
use core_profiles::{model::LoaderKind, repo::ProfileRepo};
use core_stats::{evaluate_badges, BadgeUnlockedEvent};
use eclat_core::error::{CommandError, EclatError};
use eclat_core::settings::SettingsStore;
use tauri::{AppHandle, Emitter, State};

use crate::state::{AppState, JobManager};

struct JobGuard<'a> {
    jobs: &'a JobManager,
    id: String,
}

impl Drop for JobGuard<'_> {
    fn drop(&mut self) {
        self.jobs.finish(&self.id);
    }
}

fn api() -> Result<ModrinthClient, CommandError> {
    let client = ModrinthClient::http_client().map_err(CommandError::from)?;
    Ok(ModrinthClient::new(client))
}

fn interrupted() -> CommandError {
    CommandError::from(EclatError::Internal(
        "L'opération sur les mods a été interrompue. Réessaie.".to_string(),
    ))
}

#[tauri::command]
pub async fn search_mods(
    query: String,
    mc_version: String,
    loader: String,
    offset: u32,
    limit: Option<u32>,
) -> Result<ModSearchResult, CommandError> {
    let loader = LoaderKind::from_str(&loader).ok_or_else(|| {
        CommandError::from(EclatError::Validation(
            "Ce chargeur est inconnu.".to_string(),
        ))
    })?;
    let api = api()?;
    search_modrinth(
        &api,
        &query,
        &mc_version,
        loader,
        offset,
        limit.unwrap_or(20),
    )
    .await
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn install_mod(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
) -> Result<InstallReport, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let (job_id, _cancel, _pid) = state
        .jobs
        .create("mod", Some(&profile_id))
        .map_err(CommandError::from)?;
    let _job = JobGuard {
        jobs: &state.jobs,
        id: job_id,
    };
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let api = api()?;
    let report = install_modrinth_mod(&api, &state.paths, &profile, &project_id)
        .await
        .map_err(CommandError::from)?;
    let db = state.db.clone();
    let paths = state.paths.clone();
    let stats_profile_id = profile_id.clone();
    if let Ok(Ok(summary)) = tauri::async_runtime::spawn_blocking(move || {
        evaluate_badges(&db, &paths, &stats_profile_id)
    })
    .await
    {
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
                        badges: summary.newly_unlocked,
                    },
                );
            }
        }
    }
    Ok(report)
}

#[tauri::command]
pub async fn list_installed_mods(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<InstalledMod>, CommandError> {
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || list_mods(&paths, &profile_id))
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn remove_mod(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
) -> Result<bool, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        remove_installed_mod(&paths, &profile_id, &project_id)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}
