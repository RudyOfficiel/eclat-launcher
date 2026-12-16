use eclat_core::error::{CommandError, EclatError};
use eclat_core::update_feedback::friendly_update_error;
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::{Error as UpdateError, UpdaterExt};

use crate::state::AppState;

const RELEASES_URL: &str = "https://github.com/RudyOfficiel/eclat-launcher/releases/latest";
const UPDATE_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub version: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateProgress {
    downloaded: u64,
    total: u64,
    percent: f64,
}

fn update_command_error(raw: String, installing: bool) -> CommandError {
    CommandError::from(EclatError::Internal(friendly_update_error(
        &raw, installing,
    )))
}

/// Interroge GitHub pour savoir si une version plus récente est publiée.
/// Renvoie `None` quand le launcher est déjà à jour.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<UpdateInfo>, CommandError> {
    let updater = app
        .updater_builder()
        .timeout(UPDATE_TIMEOUT)
        .build()
        .map_err(|error| update_command_error(error.to_string(), false))?;
    match updater.check().await {
        Ok(Some(update)) => Ok(Some(UpdateInfo {
            current_version: update.current_version.clone(),
            version: update.version.clone(),
            notes: update.body.clone().unwrap_or_default(),
        })),
        Ok(None) => Ok(None),
        // Une release sans fichier pour Windows 64 bits n'est pas une erreur
        // pour le joueur : aucune mise à jour ne le concerne.
        Err(UpdateError::TargetNotFound(_)) | Err(UpdateError::TargetsNotFound(_)) => Ok(None),
        Err(error) => Err(update_command_error(error.to_string(), false)),
    }
}

/// Télécharge la mise à jour, vérifie sa signature puis lance l'installateur.
/// Sous Windows, le plugin ferme le launcher et l'installateur le redémarre
/// tout seul à la fin (mode passif, sans clic).
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), CommandError> {
    state.ensure_no_active_jobs().map_err(CommandError::from)?;
    let _update_guard = state.try_update_lock().map_err(CommandError::from)?;
    let updater = app
        .updater_builder()
        .timeout(UPDATE_TIMEOUT)
        .build()
        .map_err(|error| update_command_error(error.to_string(), true))?;
    let update = match updater.check().await {
        Ok(Some(update)) => update,
        Ok(None) => {
            return Err(CommandError::from(EclatError::NotFound(
                "Éclat Launcher est déjà à jour.".to_string(),
            )))
        }
        Err(error) => return Err(update_command_error(error.to_string(), true)),
    };

    let downloaded = AtomicU64::new(0);
    let total = AtomicU64::new(0);
    let last_emit = Mutex::new((Instant::now() - Duration::from_secs(1), -1i32));

    let progress_app = app.clone();
    let finish_app = app.clone();

    update
        .download_and_install(
            move |chunk_length, content_length| {
                let downloaded_now = downloaded.fetch_add(chunk_length as u64, Ordering::Relaxed)
                    + chunk_length as u64;
                let total_now = match content_length {
                    Some(length) => {
                        total.store(length, Ordering::Relaxed);
                        length
                    }
                    None => total.load(Ordering::Relaxed),
                };
                let percent = if total_now > 0 {
                    (downloaded_now as f64 / total_now as f64 * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                let now = Instant::now();
                let mut guard = last_emit
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let percent_bucket = percent as i32;
                let finished = total_now > 0 && downloaded_now >= total_now;
                if now.duration_since(guard.0) >= Duration::from_millis(70)
                    || percent_bucket != guard.1
                    || finished
                {
                    *guard = (now, percent_bucket);
                    let _ = progress_app.emit(
                        "update://progress",
                        UpdateProgress {
                            downloaded: downloaded_now,
                            total: total_now,
                            percent: (percent * 10.0).round() / 10.0,
                        },
                    );
                }
            },
            move || {
                // Appelé juste avant le contrôle de la signature.
                let _ = finish_app.emit("update://verifying", ());
            },
        )
        .await
        .map_err(|error| update_command_error(error.to_string(), true))?;
    // Si le processus n'a pas encore été fermé par l'installateur, l'interface
    // passe à l'étape d'installation (signature déjà vérifiée par le plugin).
    let _ = app.emit("update://installing", ());

    Ok(())
}

/// Ouvre la page GitHub des versions dans le navigateur du joueur.
/// Sert de solution de secours si la mise à jour intégrée échoue.
#[tauri::command]
pub fn open_releases_page(app: AppHandle) -> Result<(), CommandError> {
    app.opener()
        .open_url(RELEASES_URL, None::<&str>)
        .map_err(|_| {
            CommandError::from(EclatError::Validation(
                "Impossible d'ouvrir le navigateur. Va sur github.com/RudyOfficiel/eclat-launcher/releases/latest pour télécharger la nouvelle version."
                    .to_string(),
            ))
        })
}
