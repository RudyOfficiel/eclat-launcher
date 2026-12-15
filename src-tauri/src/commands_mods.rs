use core_mods::{
    install_mod as install_modrinth_mod, list_installed_mods as list_mods,
    remove_mod as remove_installed_mod, search_mods as search_modrinth, InstalledMod,
    InstallReport, ModSearchResult, ModrinthClient,
};
use core_profiles::{model::LoaderKind, repo::ProfileRepo};
use eclat_core::error::CommandError;
use tauri::State;

use crate::state::AppState;

fn api() -> Result<ModrinthClient, CommandError> {
    let client = ModrinthClient::http_client().map_err(CommandError::from)?;
    Ok(ModrinthClient::new(client))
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
        CommandError::from(eclat_core::error::EclatError::Validation(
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
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
) -> Result<InstallReport, CommandError> {
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    let api = api()?;
    install_modrinth_mod(&api, &state.paths, &profile, &project_id)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn list_installed_mods(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Vec<InstalledMod>, CommandError> {
    list_mods(&state.paths, &profile_id).map_err(CommandError::from)
}

#[tauri::command]
pub fn remove_mod(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
) -> Result<bool, CommandError> {
    remove_installed_mod(&state.paths, &profile_id, &project_id).map_err(CommandError::from)
}
