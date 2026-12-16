use core_mods::{
    get_installed_modpack as get_modpack, install_modpack as install_modrinth_modpack,
    remove_modpack as remove_installed_modpack, search_modpacks as search_modrinth_modpacks,
    InstalledModpack, ModpackInstallReport, ModpackRemovalReport, ModSearchResult, ModrinthClient,
};
use core_profiles::{model::LoaderKind, repo::ProfileRepo};
use eclat_core::error::{CommandError, EclatError};
use tauri::State;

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
        "L'opération sur le modpack a été interrompue. Réessaie.".to_string(),
    ))
}

#[tauri::command]
pub async fn search_modpacks(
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
    search_modrinth_modpacks(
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
pub async fn install_modpack(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
) -> Result<ModpackInstallReport, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let (job_id, _cancel, _pid) = state
        .jobs
        .create("modpack", Some(&profile_id))
        .map_err(CommandError::from)?;
    let _job = JobGuard {
        jobs: &state.jobs,
        id: job_id,
    };
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let api = api()?;
    install_modrinth_modpack(&api, &state.paths, &profile, &project_id)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_installed_modpack(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Option<InstalledModpack>, CommandError> {
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || get_modpack(&paths, &profile_id))
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn remove_modpack(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ModpackRemovalReport, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || remove_installed_modpack(&paths, &profile_id))
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)
}
