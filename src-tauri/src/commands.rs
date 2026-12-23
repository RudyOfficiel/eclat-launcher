use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use core_java::{detect_java, resolve_java, JavaInstallation};
use core_minecraft::install::{install_vanilla, InstallProgress};
use core_minecraft::launch::{
    build_launch_plan, read_version_json, spawn, LaunchProfile, LaunchSettings, LocalSkin,
};
use core_minecraft::manifest::{fetch_manifest, VersionSummary};
use core_profiles::{
    model::{LoaderKind, NewProfile, Profile},
    repo::ProfileRepo,
};
use core_stats::{
    evaluate_badges, finalize_session, heartbeat_session, set_session_pid, start_session,
    BadgeUnlockedEvent,
};
use downloader::DownloadProgress;
use eclat_core::{
    db::Database,
    error::{friendly_message, CommandError, EclatError},
    paths::AppPaths,
    settings::{Settings, SettingsStore},
    versions::{remove_unused_versions, InstalledVersion, VersionStore},
};
use serde::{Deserialize, Deserializer, Serialize};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteProfileReport {
    pub removed_instance: bool,
    pub removed_versions: Vec<String>,
    pub removed_backups: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPathsInfo {
    pub root: String,
    pub instances: String,
    pub shared: String,
    pub logs: String,
    pub backups: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgressEvent {
    pub job_id: String,
    pub kind: String,
    pub stage: String,
    pub message: String,
    pub current: usize,
    pub total: usize,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobFinishedEvent {
    pub job_id: String,
    pub kind: String,
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchLogEvent {
    pub job_id: String,
    pub line: String,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, CommandError> {
    SettingsStore::new(&state.db)
        .load()
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, CommandError> {
    if let Some(skin_id) = settings.selected_skin_id.as_deref() {
        if !core_skin::is_valid_id(skin_id) {
            return Err(CommandError::from(EclatError::Validation(
                "Le skin sélectionné est introuvable.".to_string(),
            )));
        }
    }
    SettingsStore::new(&state.db)
        .save(&settings)
        .map_err(CommandError::from)?;
    Ok(settings)
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Result<Vec<Profile>, CommandError> {
    ProfileRepo::new(&state.db)
        .list()
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn create_profile(
    state: State<'_, AppState>,
    profile: NewProfile,
) -> Result<Profile, CommandError> {
    ProfileRepo::new(&state.db)
        .create(profile)
        .map_err(CommandError::from)
}

/// Distingue un champ absent (`None`) d'un champ explicitement `null`
/// (`Some(None)`) dans le JSON envoyé par l'interface.
fn double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfilePayload {
    name: String,
    #[serde(default, deserialize_with = "double_option")]
    player_name: Option<Option<String>>,
    description: Option<String>,
    mc_version: String,
    loader: LoaderKind,
    #[serde(default, deserialize_with = "double_option")]
    loader_version: Option<Option<String>>,
    ram_mb: u32,
}

#[tauri::command]
pub fn update_profile(
    state: State<'_, AppState>,
    id: String,
    profile: UpdateProfilePayload,
) -> Result<Profile, CommandError> {
    state.ensure_no_active_job(&id).map_err(CommandError::from)?;
    let repo = ProfileRepo::new(&state.db);
    let mut existing = repo.get(&id).map_err(CommandError::from)?;
    let player_name = match profile.player_name {
        Some(value) => value,
        None => existing.player_name.clone(),
    };
    let loader_changed = profile.loader != existing.loader
        || existing.mc_version.trim() != profile.mc_version.trim();
    let loader_version = match profile.loader_version {
        Some(value) => value,
        None if profile.loader == LoaderKind::Vanilla => None,
        None if loader_changed => None,
        None => existing.loader_version.clone(),
    };
    let replacement = NewProfile {
        name: profile.name,
        player_name,
        description: Some(profile.description.unwrap_or_default()),
        mc_version: profile.mc_version,
        loader: profile.loader,
        loader_version: loader_version.clone(),
        ram_mb: profile.ram_mb,
    };
    replacement.validate().map_err(CommandError::from)?;
    existing.name = replacement.name;
    existing.player_name = replacement.player_name;
    existing.description = replacement.description.unwrap_or_default();
    existing.mc_version = replacement.mc_version;
    existing.loader = replacement.loader;
    existing.loader_version = replacement.loader_version;
    existing.ram_mb = replacement.ram_mb;
    repo.update(&existing).map_err(CommandError::from)?;
    Ok(existing)
}

fn delete_profile_blocking(
    paths: &AppPaths,
    db: &Database,
    id: &str,
) -> Result<DeleteProfileReport, EclatError> {
    let repo = ProfileRepo::new(db);
    let profile = repo.get(id)?;
    let profiles = repo.list()?;
    if profiles.len() <= 1 {
        return Err(EclatError::Validation(
            "Tu dois garder au moins un profil.".to_string(),
        ));
    }

    let mut kept_versions = HashSet::new();
    for other in profiles.iter().filter(|other| other.id != id) {
        for version_id in core_loaders::profile_version_ids(paths, other) {
            kept_versions.insert(version_id);
        }
    }
    let candidate_versions = core_loaders::profile_version_ids(paths, &profile);

    // Les fichiers sont retirés avant la ligne SQLite : un profil ne doit
    // jamais rester affiché sans ses données.
    let instance_dir = paths.instance_dir(id)?;
    let removed_instance = remove_directory(&instance_dir)?;

    let marker = paths
        .versions_dir()
        .join(format!(".eclat-loader-{id}.json"));
    if marker.is_file() {
        let _ = std::fs::remove_file(&marker);
    }

    let removed_backups = remove_directory(&paths.backups_dir().join(id))?;

    repo.delete(id)?;

    // Le nettoyage des versions est un complément : le profil est déjà supprimé,
    // une version restante ne doit pas laisser un profil sans ses données.
    let removed_versions =
        remove_unused_versions(paths, db, &candidate_versions, &kept_versions).unwrap_or_default();

    let store = SettingsStore::new(db);
    let mut settings = store.load()?;
    if settings.active_profile_id.as_deref() == Some(id) {
        if let Some(next) = repo.list()?.first() {
            settings.active_profile_id = Some(next.id.clone());
            store.save(&settings)?;
        }
    }

    Ok(DeleteProfileReport {
        removed_instance,
        removed_versions,
        removed_backups,
    })
}

/// Retire toutes les données d'un profil : son instance (mondes, mods,
/// options), ses sauvegardes, et les versions de Minecraft ou de loader qui
/// n'ont été installées que pour lui. Les versions encore utilisées par un
/// autre profil sont conservées.
#[tauri::command]
pub async fn delete_profile(
    state: State<'_, AppState>,
    id: String,
) -> Result<DeleteProfileReport, CommandError> {
    state.ensure_no_active_job(&id).map_err(CommandError::from)?;
    let _guard = state.try_data_lock().map_err(CommandError::from)?;
    let paths = state.paths.clone();
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || delete_profile_blocking(&paths, &db, &id))
        .await
        .map_err(|_| {
            CommandError::from(EclatError::Internal(
                "La suppression du profil a été interrompue.".to_string(),
            ))
        })?
        .map_err(CommandError::from)
}

fn remove_directory(path: &Path) -> Result<bool, EclatError> {
    if !path.is_dir() {
        return Ok(false);
    }
    std::fs::remove_dir_all(path).map_err(|_| {
        EclatError::Internal(format!(
            "Le dossier {} n'a pas pu être supprimé. Ferme Minecraft ou l'explorateur qui l'utilise, puis réessaie.",
            path.display()
        ))
    })?;
    Ok(true)
}

#[tauri::command]
pub fn duplicate_profile(state: State<'_, AppState>, id: String) -> Result<Profile, CommandError> {
    ProfileRepo::new(&state.db)
        .duplicate(&id)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn set_active_profile(
    state: State<'_, AppState>,
    id: String,
) -> Result<Settings, CommandError> {
    let repo = ProfileRepo::new(&state.db);
    repo.get(&id).map_err(CommandError::from)?;
    let store = SettingsStore::new(&state.db);
    let mut settings = store.load().map_err(CommandError::from)?;
    settings.active_profile_id = Some(id);
    store.save(&settings).map_err(CommandError::from)?;
    Ok(settings)
}

#[tauri::command]
pub async fn list_minecraft_versions(
    include_snapshots: bool,
) -> Result<Vec<VersionSummary>, CommandError> {
    let client = core_minecraft::http_client().map_err(CommandError::from)?;
    let manifest = fetch_manifest(&client).await.map_err(CommandError::from)?;
    Ok(manifest
        .versions
        .into_iter()
        .filter(|version| include_snapshots || version.version_type == "release")
        .collect())
}

#[tauri::command]
pub fn list_installed_versions(
    state: State<'_, AppState>,
) -> Result<Vec<InstalledVersion>, CommandError> {
    VersionStore::new(&state.db)
        .list()
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_java_installations() -> Vec<JavaInstallation> {
    tauri::async_runtime::spawn_blocking(detect_java)
        .await
        .unwrap_or_default()
}

#[tauri::command]
pub fn get_app_paths(state: State<'_, AppState>) -> AppPathsInfo {
    AppPathsInfo {
        root: state.paths.root().to_string_lossy().to_string(),
        instances: state.paths.instances_dir().to_string_lossy().to_string(),
        shared: state.paths.shared_dir().to_string_lossy().to_string(),
        logs: state.paths.logs_dir().to_string_lossy().to_string(),
        backups: state.paths.backups_dir().to_string_lossy().to_string(),
    }
}

#[tauri::command]
pub async fn read_latest_log(state: State<'_, AppState>) -> Result<Vec<String>, CommandError> {
    let path = state.paths.logs_dir().join("latest.log");
    tauri::async_runtime::spawn_blocking(move || read_latest_log_blocking(&path))
        .await
        .map_err(|_| {
            CommandError::from(EclatError::Internal(
                "La lecture du journal a été interrompue.".to_string(),
            ))
        })?
        .map_err(CommandError::from)
}

fn read_latest_log_blocking(path: &Path) -> Result<Vec<String>, EclatError> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = read_tail_bytes(path, 2 * 1024 * 1024)?;
    let content = String::from_utf8_lossy(&bytes);
    let lines: Vec<String> = content.lines().map(str::to_string).collect();
    let start = lines.len().saturating_sub(500);
    Ok(lines[start..].to_vec())
}

fn read_tail_bytes(path: &Path, max_bytes: usize) -> Result<Vec<u8>, EclatError> {
    let mut file = std::fs::File::open(path)?;
    let length = file.metadata()?.len();
    let max_bytes = max_bytes as u64;
    let start = length.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::with_capacity((length - start).min(max_bytes) as usize);
    file.read_to_end(&mut bytes)?;
    if start > 0 {
        if let Some(newline) = bytes.iter().position(|byte| *byte == b'\n') {
            bytes.drain(..=newline);
        }
    }
    Ok(bytes)
}

#[tauri::command]
pub async fn start_install(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
    version_id: String,
    installer_version: Option<bool>,
) -> Result<String, CommandError> {
    let version_id = version_id.trim().to_string();
    if version_id.is_empty() {
        return Err(CommandError::from(EclatError::Validation(
            "Choisis une version Minecraft à installer.".to_string(),
        )));
    }
    eclat_core::paths::validate_file_component(&version_id).map_err(CommandError::from)?;
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    if profile.loader != LoaderKind::Vanilla {
        if !core_loaders::is_supported(profile.loader) {
            return Err(CommandError::from(EclatError::Validation(
                    "Ce loader n'est pas pris en charge. Choisis Vanilla, Fabric, Quilt, Forge ou NeoForge."
                        .to_string(),
            )));
        }
        if installer_version == Some(true) || profile.mc_version.trim() != version_id {
            let mut target = profile.clone();
            target.mc_version = version_id.clone();
            target.loader_version = None;
            return start_loader_install(app, state, target, Some(version_id)).await;
        }
        return start_loader_install(app, state, profile, None).await;
    }
    let settings = SettingsStore::new(&state.db)
        .load()
        .map_err(CommandError::from)?;
    let concurrency = settings.max_concurrent_downloads as usize;
    let custom_java = settings.java_path.clone();
    let (job_id, cancel, _pid) = state
        .jobs
        .create("install", Some(&profile_id))
        .map_err(CommandError::from)?;
    let app_for_task = app.clone();
    let job_id_for_task = job_id.clone();
    let profile_id_for_task = profile_id.clone();

    tauri::async_runtime::spawn(async move {
        let state = app_for_task.state::<AppState>();
        let progress_app = app_for_task.clone();
        let progress_job = job_id_for_task.clone();
        let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
        let last_stage = Arc::new(Mutex::new(String::new()));

        let result = install_vanilla(
            &state.paths,
            &state.db,
            &version_id,
            custom_java.as_deref(),
            concurrency,
            cancel.clone(),
            Arc::new(move |progress: InstallProgress| {
                let stage = progress.stage.as_str().to_string();
                let should_emit = {
                    let mut last = last_emit
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    let mut previous_stage = last_stage
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    if *previous_stage != stage || last.elapsed() >= Duration::from_millis(120) {
                        *last = Instant::now();
                        *previous_stage = stage.clone();
                        true
                    } else {
                        false
                    }
                };
                if should_emit {
                    emit_progress(
                        &progress_app,
                        &progress_job,
                        "install",
                        &stage,
                        &progress.message,
                        progress.current,
                        progress.total,
                        progress.bytes_downloaded,
                        progress.bytes_total,
                    );
                }
            }),
        )
        .await;

        match result {
            Ok(report) => {
                // Une installation Vanilla réussie sélectionne la version dans
                // le profil, comme l'annonce l'interface.
                let selected = (|| -> Result<(), EclatError> {
                    let repo = ProfileRepo::new(&state.db);
                    let mut stored = repo.get(&profile_id_for_task)?;
                    stored.mc_version = version_id.clone();
                    stored.loader = LoaderKind::Vanilla;
                    stored.loader_version = None;
                    repo.update(&stored)
                })();
                if let Err(error) = selected {
                    eprintln!(
                        "[Éclat] La version {version_id} n'a pas pu être sélectionnée automatiquement : {error}"
                    );
                }
                emit_finished(
                    &app_for_task,
                    &job_id_for_task,
                    "install",
                    true,
                    &format!(
                        "{} est installé. Java {} est prêt.",
                        version_id, report.java.major
                    ),
                );
            }
            Err(error) => {
                let message = match error {
                    EclatError::Cancelled(_) => "Installation annulée.".to_string(),
                    other => friendly_message(&other),
                };
                emit_finished(&app_for_task, &job_id_for_task, "install", false, &message);
            }
        }
        state.jobs.finish(&job_id_for_task);
    });

    Ok(job_id)
}

#[tauri::command]
pub async fn start_launch(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<String, CommandError> {
    let profile = ProfileRepo::new(&state.db)
        .get(&profile_id)
        .map_err(CommandError::from)?;
    if core_stats::profile_has_running_session(&state.db, &profile_id)
        .map_err(CommandError::from)?
    {
        return Err(CommandError::from(EclatError::Validation(
            "Minecraft est déjà en cours pour ce profil. Ferme le jeu avant de lancer une autre partie."
                .to_string(),
        )));
    }
    let version_id = if profile.loader == LoaderKind::Vanilla {
        profile.mc_version.clone()
    } else {
        core_loaders::loader_version_id_for_profile(&state.paths, &profile)
            .map_err(CommandError::from)?
    };
    if VersionStore::new(&state.db)
        .get(&version_id)
        .map_err(CommandError::from)?
        .is_none()
    {
        return Err(CommandError::from(EclatError::NotFound(format!(
            "La version {version_id} n'est pas installée. Installe-la depuis l'onglet Versions."
        ))));
    }
    let settings = SettingsStore::new(&state.db)
        .load()
        .map_err(CommandError::from)?;
    let (job_id, cancel, pid) = state
        .jobs
        .create("launch", Some(&profile_id))
        .map_err(CommandError::from)?;
    let app_for_task = app.clone();
    let job_id_for_task = job_id.clone();

    tauri::async_runtime::spawn(async move {
        let state = app_for_task.state::<AppState>();
        emit_progress(
            &app_for_task,
            &job_id_for_task,
            "launch",
            "preparing",
            "Préparation du lancement",
            0,
            0,
            0,
            0,
        );

        let version = match read_version_json(&state.paths, &version_id) {
            Ok(version) => version,
            Err(error) => {
                emit_finished(
                    &app_for_task,
                    &job_id_for_task,
                    "launch",
                    false,
                    &friendly_message(&error),
                );
                state.jobs.finish(&job_id_for_task);
                return;
            }
        };

        let (component, major) = version
            .java_version
            .as_ref()
            .map(|java| (java.component.clone(), java.major_version))
            .unwrap_or_else(|| ("jre-legacy".to_string(), 8));
        let java_app = app_for_task.clone();
        let java_job = job_id_for_task.clone();
        let java = match resolve_java(
            &state.paths,
            settings.java_path.as_deref(),
            &component,
            major,
            cancel.clone(),
            Arc::new(move |progress: DownloadProgress| {
                emit_progress(
                    &java_app,
                    &java_job,
                    "launch",
                    "java",
                    &progress.current_label,
                    progress.completed_files,
                    progress.total_files,
                    progress.bytes_downloaded,
                    progress.bytes_total,
                );
            }),
        )
        .await
        {
            Ok(java) => java,
            Err(error) => {
                let message = match error {
                    EclatError::Cancelled(_) => "Lancement annulé.".to_string(),
                    other => friendly_message(&other),
                };
                emit_finished(&app_for_task, &job_id_for_task, "launch", false, &message);
                state.jobs.finish(&job_id_for_task);
                return;
            }
        };

        let local_skin = match settings.selected_skin_id.as_deref() {
            None => None,
            Some(skin_id) => {
                let runtime_dir = state.paths.root().join(core_skin::RUNTIME_DIR_NAME);
                let agent_source = match app_for_task
                    .path()
                    .resolve(core_skin::AGENT_RESOURCE_PATH, BaseDirectory::Resource)
                {
                    Ok(path) => path,
                    Err(_) => {
                        let message = "Le fichier d'application des skins est absent. Réinstalle le launcher.".to_string();
                        emit_finished(&app_for_task, &job_id_for_task, "launch", false, &message);
                        state.jobs.finish(&job_id_for_task);
                        return;
                    }
                };
                match core_skin::prepare_runtime(&runtime_dir, skin_id, &agent_source) {
                    Ok(prepared) => Some(LocalSkin {
                        agent_jar: prepared.agent_jar,
                        skin_png: prepared.skin_png,
                    }),
                    Err(message) => {
                        emit_finished(&app_for_task, &job_id_for_task, "launch", false, &message);
                        state.jobs.finish(&job_id_for_task);
                        return;
                    }
                }
            }
        };
        let launch_profile = LaunchProfile {
            id: profile.id.clone(),
            name: profile.name.clone(),
            player_name: profile.player_name.clone(),
            mc_version: profile.mc_version.clone(),
            ram_mb: profile.ram_mb,
        };
        let launch_settings = LaunchSettings {
            local_username: settings.local_username.clone(),
            jvm_args: settings.jvm_args.clone(),
            resolution_width: settings.resolution_width,
            resolution_height: settings.resolution_height,
            fullscreen: settings.fullscreen,
            local_skin,
        };
        let plan = match build_launch_plan(
            &state.paths,
            &version,
            &launch_profile,
            &launch_settings,
            &java,
        ) {
            Ok(plan) => plan,
            Err(error) => {
                emit_finished(
                    &app_for_task,
                    &job_id_for_task,
                    "launch",
                    false,
                    &friendly_message(&error),
                );
                state.jobs.finish(&job_id_for_task);
                return;
            }
        };

        if let Ok(instance_dir) = state.paths.instance_dir(&profile.id) {
            // Ajoute ou met à jour le serveur officiel Astralith dans la liste
            // Multijoueur de Minecraft avant le démarrage du jeu.
            let _ = core_stats::ensure_default_server_in_instance(&instance_dir);
        }
        emit_progress(
            &app_for_task,
            &job_id_for_task,
            "launch",
            "starting",
            "Démarrage de Minecraft",
            0,
            0,
            0,
            0,
        );
        let mut child = match spawn(&plan) {
            Ok(child) => child,
            Err(error) => {
                emit_finished(
                    &app_for_task,
                    &job_id_for_task,
                    "launch",
                    false,
                    &friendly_message(&error),
                );
                state.jobs.finish(&job_id_for_task);
                return;
            }
        };
        let child_pid = child.id();
        if let Ok(mut slot) = pid.lock() {
            *slot = Some(child_pid);
        }
        if cancel.is_cancelled() {
            let _ = child.kill();
        }
        let session_id = if cancel.is_cancelled() {
            None
        } else {
            start_session(&state.db, &profile.id, &version_id, profile.loader.as_str()).ok()
        };
        if let Some(session_id) = session_id {
            // La session est liée au processus Java : si le launcher se ferme
            // pendant la partie, elle pourra être clôturée à la prochaine
            // ouverture sans être perdue.
            let _ = set_session_pid(&state.db, session_id, child_pid);
            let _ = heartbeat_session(&state.db, session_id);
        }
        let close_on_start = settings.close_launcher_on_game_start;
        let session_tracker = session_id.map(|session_id| {
            Arc::new(SessionTracker {
                db: state.db.clone(),
                session_id,
                last_heartbeat: Mutex::new(Instant::now()),
                close_on_start,
            })
        });

        let _ = std::fs::create_dir_all(state.paths.logs_dir());
        let logs_dir = state.paths.logs_dir();
        let log_path = logs_dir.join("latest.log");
        if std::fs::metadata(&log_path).is_ok_and(|metadata| metadata.len() > 10 * 1024 * 1024) {
            let previous = logs_dir.join("latest.prev.log");
            let _ = std::fs::remove_file(&previous);
            let _ = std::fs::rename(&log_path, &previous);
        }
        let log_file = Arc::new(Mutex::new(std::fs::File::create(&log_path).ok()));
        if let Ok(mut guard) = log_file.lock() {
            if let Some(file) = guard.as_mut() {
                let _ = writeln!(
                    file,
                    "[Éclat] Lancement de {} avec Java {} ({})",
                    profile.mc_version,
                    java.version,
                    java.path.display()
                );
            }
        }

        let game_started = Arc::new(AtomicBool::new(false));
        let stdout_thread = spawn_log_reader(
            child.stdout.take(),
            app_for_task.clone(),
            job_id_for_task.clone(),
            Arc::clone(&log_file),
            Arc::clone(&game_started),
            session_tracker.clone(),
        );
        let stderr_thread = spawn_log_reader(
            child.stderr.take(),
            app_for_task.clone(),
            job_id_for_task.clone(),
            Arc::clone(&log_file),
            Arc::clone(&game_started),
            session_tracker.clone(),
        );

        // Attendre la fin de Minecraft dans un thread bloquant dédié pour ne
        // pas immobiliser un worker Tokio pendant toute la partie.
        let status = match tauri::async_runtime::spawn_blocking(move || child.wait()).await {
            Ok(result) => result,
            Err(error) => Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                error.to_string(),
            )),
        };
        if let Some(handle) = stdout_thread {
            let _ = handle.join();
        }
        if let Some(handle) = stderr_thread {
            let _ = handle.join();
        }
        if let Ok(mut slot) = pid.lock() {
            *slot = None;
        }
        let _ = ProfileRepo::new(&state.db).touch_last_played(&profile.id);

        let cancelled = cancel.is_cancelled();
        let log_tail = read_log_tail(&log_path, 96 * 1024);
        let (ok, message) = if cancelled {
            (false, "Lancement arrêté.".to_string())
        } else {
            match status {
                Ok(status) if status.success() => (true, "Minecraft s'est fermé.".to_string()),
                Ok(status) => (
                    false,
                    core_minecraft::launch::explain_exit(status.code(), &log_tail),
                ),
                Err(error) => (false, friendly_message(&EclatError::Io(error))),
            }
        };
        emit_finished(&app_for_task, &job_id_for_task, "launch", ok, &message);
        if let Some(session_id) = session_id {
            let _ = finalize_session(&state.db, &state.paths, session_id, ok);
            if let Ok(summary) = evaluate_badges(&state.db, &state.paths, &profile.id) {
                if !summary.newly_unlocked.is_empty() {
                    let badges_enabled = SettingsStore::new(&state.db)
                        .load()
                        .map(|settings| settings.badges_enabled)
                        .unwrap_or(true);
                    if badges_enabled {
                        let _ = app_for_task.emit(
                            "badge://unlocked",
                            BadgeUnlockedEvent {
                                profile_id: profile.id.clone(),
                                badges: summary.newly_unlocked,
                            },
                        );
                    }
                }
            }
        }
        state.jobs.finish(&job_id_for_task);
    });

    Ok(job_id)
}

#[tauri::command]
pub fn cancel_job(state: State<'_, AppState>, job_id: String) -> bool {
    state.jobs.cancel(&job_id)
}

/// Installe un loader (Fabric, Quilt, Forge ou NeoForge) dans une tâche
/// annulable. La version Vanilla de base est installée d'abord, puis le
/// profil du loader est fusionné.
async fn start_loader_install(
    app: AppHandle,
    state: State<'_, AppState>,
    profile: Profile,
    target_mc_version: Option<String>,
) -> Result<String, CommandError> {
    let settings = SettingsStore::new(&state.db)
        .load()
        .map_err(CommandError::from)?;
    let concurrency = settings.max_concurrent_downloads as usize;
    let custom_java = settings.java_path.clone();
    let (job_id, cancel, _pid) = state
        .jobs
        .create("install", Some(&profile.id))
        .map_err(CommandError::from)?;
    let app_for_task = app.clone();
    let job_id_for_task = job_id.clone();
    let profile_for_task = profile.clone();

    tauri::async_runtime::spawn(async move {
        let state = app_for_task.state::<AppState>();
        let progress = install_progress_handler(app_for_task.clone(), job_id_for_task.clone());
        let result = core_loaders::install_loader_profile(
            &state.paths,
            &state.db,
            &profile_for_task,
            custom_java.as_deref(),
            concurrency,
            cancel.clone(),
            progress,
        )
        .await;

        match result {
            Ok(install) => {
                let saved = (|| -> Result<(), EclatError> {
                    let repo = ProfileRepo::new(&state.db);
                    let mut stored = repo.get(&profile_for_task.id)?;
                    stored.loader_version = Some(install.loader_version.clone());
                    if let Some(target) = &target_mc_version {
                        stored.mc_version = target.clone();
                    }
                    repo.update(&stored)
                })();
                match saved {
                    Ok(()) => emit_finished(
                        &app_for_task,
                        &job_id_for_task,
                        "install",
                        true,
                        &format!("{} est installé.", install.version_id),
                    ),
                    Err(error) => emit_finished(
                        &app_for_task,
                        &job_id_for_task,
                        "install",
                        false,
                        &friendly_message(&error),
                    ),
                }
            }
            Err(error) => {
                let message = match error {
                    EclatError::Cancelled(_) => "Installation annulée.".to_string(),
                    other => friendly_message(&other),
                };
                emit_finished(&app_for_task, &job_id_for_task, "install", false, &message);
            }
        }
        state.jobs.finish(&job_id_for_task);
    });

    Ok(job_id)
}

/// Début et fin du journal, pour reconnaître une cause d'arrêt connue sans
/// charger tout le fichier en mémoire.
fn read_log_tail(path: &Path, max_bytes: usize) -> String {
    let Ok(tail_bytes) = read_tail_bytes(path, max_bytes) else {
        return String::new();
    };
    let tail = String::from_utf8_lossy(&tail_bytes).to_string();
    let total = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    if total > (max_bytes as u64) + 64 * 1024 {
        if let Ok(mut file) = std::fs::File::open(path) {
            let mut head = vec![0u8; 32 * 1024];
            if let Ok(read) = file.read(&mut head) {
                head.truncate(read);
                let head_text = String::from_utf8_lossy(&head);
                return format!("{head_text}\n{tail}");
            }
        }
    }
    tail
}

/// Progression d'installation limitée à un événement toutes les 120 ms, ou à
/// chaque changement d'étape.
fn install_progress_handler(
    app: AppHandle,
    job_id: String,
) -> Arc<dyn Fn(InstallProgress) + Send + Sync> {
    let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(1)));
    let last_stage = Arc::new(Mutex::new(String::new()));
    Arc::new(move |progress: InstallProgress| {
        let stage = progress.stage.as_str().to_string();
        let should_emit = {
            let mut last = last_emit
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut previous_stage = last_stage
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if *previous_stage != stage || last.elapsed() >= Duration::from_millis(120) {
                *last = Instant::now();
                *previous_stage = stage.clone();
                true
            } else {
                false
            }
        };
        if should_emit {
            emit_progress(
                &app,
                &job_id,
                "install",
                &stage,
                &progress.message,
                progress.current,
                progress.total,
                progress.bytes_downloaded,
                progress.bytes_total,
            );
        }
    })
}

fn emit_progress(
    app: &AppHandle,
    job_id: &str,
    kind: &str,
    stage: &str,
    message: &str,
    current: usize,
    total: usize,
    bytes_downloaded: u64,
    bytes_total: u64,
) {
    let percent = if bytes_total > 0 {
        (bytes_downloaded as f64 / bytes_total as f64) * 100.0
    } else if total > 0 {
        (current as f64 / total as f64) * 100.0
    } else {
        0.0
    };
    let _ = app.emit(
        "job://progress",
        JobProgressEvent {
            job_id: job_id.to_string(),
            kind: kind.to_string(),
            stage: stage.to_string(),
            message: message.to_string(),
            current,
            total,
            bytes_downloaded,
            bytes_total,
            percent: percent.clamp(0.0, 100.0),
        },
    );
}

fn emit_finished(app: &AppHandle, job_id: &str, kind: &str, ok: bool, message: &str) {
    let _ = app.emit(
        "job://finished",
        JobFinishedEvent {
            job_id: job_id.to_string(),
            kind: kind.to_string(),
            ok,
            message: message.to_string(),
        },
    );
}

const MAX_LOG_LINE_BYTES: usize = 8192;

/// Suit une session de jeu pendant la lecture des journaux : battement de
/// cœur périodique pour la clôturer plus tard si le launcher se ferme, et
/// fermeture du launcher au démarrage du jeu si l'option est active.
struct SessionTracker {
    db: Database,
    session_id: i64,
    last_heartbeat: Mutex<Instant>,
    close_on_start: bool,
}

impl SessionTracker {
    fn heartbeat_now(&self) {
        let _ = heartbeat_session(&self.db, self.session_id);
        if let Ok(mut last) = self.last_heartbeat.lock() {
            *last = Instant::now();
        }
    }

    fn heartbeat_throttled(&self) {
        let due = self
            .last_heartbeat
            .lock()
            .map(|last| last.elapsed() >= Duration::from_secs(10))
            .unwrap_or(false);
        if due {
            self.heartbeat_now();
        }
    }
}

fn emit_log_line(
    app: &AppHandle,
    job_id: &str,
    log_file: &Arc<Mutex<Option<std::fs::File>>>,
    raw: &[u8],
    game_started: &AtomicBool,
    session: Option<&SessionTracker>,
) {
    let line = String::from_utf8_lossy(raw)
        .trim_end_matches('\r')
        .to_string();
    if let Ok(mut guard) = log_file.lock() {
        if let Some(file) = guard.as_mut() {
            let _ = writeln!(file, "{line}");
            let _ = file.flush();
        }
    }
    let _ = app.emit(
        "launch://log",
        LaunchLogEvent {
            job_id: job_id.to_string(),
            line: line.clone(),
        },
    );
    if let Some(tracker) = session {
        tracker.heartbeat_throttled();
    }
    // Le jeu reste « en cours » tant que le processus tourne. Dès que sa
    // sortie montre que l'écran principal est prêt, on signale « En jeu ».
    if !game_started.load(Ordering::Relaxed)
        && core_minecraft::launch::line_marks_game_started(&line)
    {
        game_started.store(true, Ordering::Relaxed);
        emit_progress(
            app,
            job_id,
            "launch",
            "running",
            "Minecraft est lancé",
            0,
            0,
            0,
            0,
        );
        if let Some(tracker) = session {
            // Dernier battement avant une éventuelle fermeture du launcher.
            tracker.heartbeat_now();
            if tracker.close_on_start {
                // Le processus Java est indépendant : fermer le launcher ne
                // l'arrête pas. La session restée ouverte sera clôturée à la
                // prochaine ouverture du launcher.
                app.exit(0);
            }
        }
    }
}

fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    stream: Option<R>,
    app: AppHandle,
    job_id: String,
    log_file: Arc<Mutex<Option<std::fs::File>>>,
    game_started: Arc<AtomicBool>,
    session: Option<Arc<SessionTracker>>,
) -> Option<std::thread::JoinHandle<()>> {
    let mut stream = stream?;
    Some(std::thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        let mut line: Vec<u8> = Vec::new();
        let mut discarding = false;
        loop {
            let read = match stream.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            for &byte in &buffer[..read] {
                if byte == b'\n' {
                    if !discarding {
                        emit_log_line(
                            &app,
                            &job_id,
                            &log_file,
                            &line,
                            &game_started,
                            session.as_deref(),
                        );
                    }
                    line.clear();
                    discarding = false;
                } else if !discarding {
                    if line.len() < MAX_LOG_LINE_BYTES {
                        line.push(byte);
                    } else {
                        // Ligne trop longue : on la coupe sans interrompre la lecture.
                        emit_log_line(
                            &app,
                            &job_id,
                            &log_file,
                            &line,
                            &game_started,
                            session.as_deref(),
                        );
                        line.clear();
                        discarding = true;
                    }
                }
            }
        }
        if !discarding && !line.is_empty() {
            emit_log_line(
                &app,
                &job_id,
                &log_file,
                &line,
                &game_started,
                session.as_deref(),
            );
        }
    }))
}
