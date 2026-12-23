mod commands;
mod commands_backup;
mod commands_mods;
mod commands_modpacks;
mod commands_stats;
mod commands_system;
mod commands_update;
mod commands_worlds;
mod state;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let app_state = state::AppState::bootstrap()
                .map_err(|error| -> Box<dyn std::error::Error> { Box::new(error) })?;
            app.manage(app_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_settings,
            commands::save_settings,
            commands::list_profiles,
            commands::create_profile,
            commands::update_profile,
            commands::delete_profile,
            commands::duplicate_profile,
            commands::set_active_profile,
            commands::list_minecraft_versions,
            commands::list_installed_versions,
            commands::get_java_installations,
            commands::get_app_paths,
            commands::read_latest_log,
            commands::start_install,
            commands::start_launch,
            commands::cancel_job,
            commands_stats::get_player_stats,
            commands_stats::get_badges,
            commands_backup::list_backups,
            commands_backup::create_backup,
            commands_backup::restore_backup,
            commands_backup::delete_backup,
            commands_backup::export_all_data,
            commands_backup::import_all_data,
            commands_backup::auto_backup_if_due,
            commands_worlds::list_worlds,
            commands_worlds::list_servers,
            commands_worlds::get_default_server_status,
            commands_worlds::add_server_favorite,
            commands_worlds::remove_server_favorite,
            commands_mods::search_mods,
            commands_mods::install_mod,
            commands_mods::list_installed_mods,
            commands_mods::remove_mod,
            commands_mods::set_mod_enabled,
            commands_mods::check_mod_updates,
            commands_mods::update_mod,
            commands_mods::search_modrinth_assets,
            commands_mods::install_modrinth_asset,
            commands_mods::list_installed_modrinth_assets,
            commands_mods::remove_modrinth_asset,
            commands_modpacks::search_modpacks,
            commands_modpacks::install_modpack,
            commands_modpacks::get_installed_modpack,
            commands_modpacks::remove_modpack,
            commands_system::get_hardware,
            commands_system::get_usage,
            commands_update::check_update,
            commands_update::install_update,
            commands_update::open_releases_page
        ])
        .run(tauri::generate_context!())
        .expect("Éclat Launcher n'a pas pu démarrer");
}
