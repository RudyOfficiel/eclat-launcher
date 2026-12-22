use core_mods::{
    check_mod_updates as check_mod_updates_core, install_asset as install_asset_core,
    install_mod as install_modrinth_mod, list_installed_assets as list_assets_core,
    list_installed_mods as list_mods, remove_asset as remove_asset_core,
    remove_mod as remove_installed_mod, search_assets as search_assets_core,
    search_mods as search_modrinth, set_mod_enabled as set_mod_enabled_core,
    update_mod as update_mod_core, AssetKind, InstallReport,
    InstalledMod, ModSearchResult, ModUpdatesReport, ModrinthClient,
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
        "L'opération sur les mods ou ressources a été interrompue. Réessaie.".to_string(),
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

/// Vérifie les mises à jour disponibles des mods installés (lecture seule).
#[tauri::command]
pub async fn check_mod_updates(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ModUpdatesReport, CommandError> {
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let api = api()?;
    check_mod_updates_core(&api, &state.paths, &profile)
        .await
        .map_err(CommandError::from)
}

/// Installe la dernière version compatible d'un mod déjà suivi.
#[tauri::command]
pub async fn update_mod(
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
    let report = update_mod_core(&api, &state.paths, &profile, &project_id)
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

/// Désactive ou réactive un mod suivi sans supprimer son fichier.
#[tauri::command]
pub async fn set_mod_enabled(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
    enabled: bool,
) -> Result<InstalledMod, CommandError> {
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        set_mod_enabled_core(&paths, &profile_id, &project_id, enabled)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn search_modrinth_assets(
    kind: String,
    query: String,
    mc_version: String,
    offset: u32,
    limit: Option<u32>,
) -> Result<ModSearchResult, CommandError> {
    let kind = AssetKind::from_key(&kind).map_err(CommandError::from)?;
    let api = api()?;
    search_assets_core(
        &api,
        kind,
        &query,
        &mc_version,
        offset,
        limit.unwrap_or(20),
    )
    .await
    .map_err(CommandError::from)
}

#[tauri::command]
pub async fn install_modrinth_asset(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
    kind: String,
) -> Result<InstallReport, CommandError> {
    let kind = AssetKind::from_key(&kind).map_err(CommandError::from)?;
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let (job_id, _cancel, _pid) = state
        .jobs
        .create("asset", Some(&profile_id))
        .map_err(CommandError::from)?;
    let _job = JobGuard {
        jobs: &state.jobs,
        id: job_id,
    };
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let api = api()?;
    install_asset_core(&api, &state.paths, &profile, &project_id, kind)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn list_installed_modrinth_assets(
    state: State<'_, AppState>,
    kind: String,
    profile_id: String,
) -> Result<Vec<InstalledMod>, CommandError> {
    let kind = AssetKind::from_key(&kind).map_err(CommandError::from)?;
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || list_assets_core(&paths, &profile_id, kind))
        .await
        .map_err(|_| interrupted())?
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn remove_modrinth_asset(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
    kind: String,
) -> Result<bool, CommandError> {
    let kind = AssetKind::from_key(&kind).map_err(CommandError::from)?;
    state
        .ensure_no_active_job(&profile_id)
        .map_err(CommandError::from)?;
    ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        remove_asset_core(&paths, &profile_id, &project_id, kind)
    })
    .await
    .map_err(|_| interrupted())?
    .map_err(CommandError::from)
}
