use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use core_profiles::repo::ProfileRepo;
use eclat_core::{
    db::Database,
    error::EclatError,
    paths::AppPaths,
    settings::{Settings, SettingsStore},
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub struct JobHandle {
    pub cancel: CancellationToken,
    pub pid: Arc<Mutex<Option<u32>>>,
    pub kind: String,
    pub profile_id: Option<String>,
}

#[derive(Default)]
pub struct JobManager {
    jobs: Mutex<HashMap<String, JobHandle>>,
}

impl JobManager {
    pub fn create(
        &self,
        kind: &str,
        profile_id: Option<&str>,
    ) -> Result<(String, CancellationToken, Arc<Mutex<Option<u32>>>), EclatError> {
        let mut jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(profile_id) = profile_id {
            if let Some(job) = jobs
                .values()
                .find(|job| job.profile_id.as_deref() == Some(profile_id))
            {
                let message = if job.kind == "launch" {
                    "Une partie est déjà en cours pour ce profil. Ferme Minecraft ou arrête-la avant de continuer."
                } else {
                    "Une installation est déjà en cours pour ce profil. Attends la fin ou annule-la."
                };
                return Err(EclatError::Validation(message.to_string()));
            }
        }
        if kind == "install" && jobs.values().any(|job| job.kind == "install") {
            return Err(EclatError::Validation(
                "Une installation est déjà en cours. Attends la fin ou annule-la.".to_string(),
            ));
        }
        let id = Uuid::new_v4().to_string();
        let cancel = CancellationToken::new();
        let pid = Arc::new(Mutex::new(None));
        jobs.insert(
            id.clone(),
            JobHandle {
                cancel: cancel.clone(),
                pid: Arc::clone(&pid),
                kind: kind.to_string(),
                profile_id: profile_id.map(str::to_string),
            },
        );
        Ok((id, cancel, pid))
    }

    pub fn has_active_for_profile(&self, profile_id: &str) -> bool {
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.values()
            .any(|job| job.profile_id.as_deref() == Some(profile_id))
    }

    pub fn has_active_jobs(&self) -> bool {
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        !jobs.is_empty()
    }

    pub fn cancel(&self, id: &str) -> bool {
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(job) = jobs.get(id) else {
            return false;
        };
        job.cancel.cancel();
        let pid = *job
            .pid
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(pid) = pid {
            kill_process(pid);
        }
        true
    }

    pub fn finish(&self, id: &str) {
        let mut jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.remove(id);
    }
}

fn kill_process(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .output();
    }
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .output();
    }
}

pub struct AppState {
    pub paths: AppPaths,
    pub db: Database,
    pub jobs: JobManager,
    pub data_lock: tokio::sync::Mutex<()>,
    pub update_lock: tokio::sync::Mutex<()>,
}

fn quarantine(path: &Path, stamp: u128) {
    if !path.exists() {
        return;
    }
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "eclat.db".to_string());
    let backup = path.with_file_name(format!("{file_name}.corrupt-{stamp}"));
    if let Err(error) = std::fs::rename(path, &backup) {
        eprintln!(
            "[Éclat] Impossible de mettre de côté {} : {error}",
            path.display()
        );
    }
}

fn quarantine_database(paths: &AppPaths, stamp: u128) {
    let db_path = paths.db_file();
    quarantine(&db_path, stamp);
    let mut wal = db_path.as_os_str().to_os_string();
    wal.push("-wal");
    quarantine(&PathBuf::from(wal), stamp);
    let mut shm = db_path.as_os_str().to_os_string();
    shm.push("-shm");
    quarantine(&PathBuf::from(shm), stamp);
}

impl AppState {
    pub fn try_data_lock(&self) -> Result<tokio::sync::MutexGuard<'_, ()>, EclatError> {
        self.data_lock.try_lock().map_err(|_| {
            EclatError::Validation(
                "Une autre opération est déjà en cours. Attends qu'elle se termine."
                    .to_string(),
            )
        })
    }

    pub fn try_update_lock(&self) -> Result<tokio::sync::MutexGuard<'_, ()>, EclatError> {
        self.update_lock.try_lock().map_err(|_| {
            EclatError::Validation(
                "Une mise à jour est déjà en cours.".to_string(),
            )
        })
    }

    pub fn ensure_no_active_job(&self, profile_id: &str) -> Result<(), EclatError> {
        if self.jobs.has_active_for_profile(profile_id) {
            return Err(EclatError::Validation(
                "Une installation ou une partie est en cours pour ce profil. Attends la fin ou annule-la."
                    .to_string(),
            ));
        }
        if core_stats::profile_has_running_session(&self.db, profile_id).unwrap_or(false) {
            return Err(EclatError::Validation(
                "Minecraft est déjà en cours pour ce profil. Ferme le jeu avant de continuer."
                    .to_string(),
            ));
        }
        Ok(())
    }

    pub fn ensure_no_active_jobs(&self) -> Result<(), EclatError> {
        if self.jobs.has_active_jobs() {
            return Err(EclatError::Validation(
                "Une installation ou une partie est en cours. Attends la fin ou annule-la."
                    .to_string(),
            ));
        }
        if core_stats::has_running_session(&self.db).unwrap_or(false) {
            return Err(EclatError::Validation(
                "Minecraft est déjà en cours. Ferme le jeu avant de continuer."
                    .to_string(),
            ));
        }
        Ok(())
    }

    pub fn bootstrap() -> Result<Self, EclatError> {
        let paths = AppPaths::resolve()?;
        paths.ensure()?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0);

        let db = match Database::open(paths.db_file()) {
            Ok(db) => db,
            Err(error) => {
                // Ne jamais mettre de côté une base valide d'une version plus
                // récente ni un fichier inaccessible pour cause de droits.
                if let EclatError::Validation(ref message) = error {
                    if message.contains("plus récente") {
                        return Err(error);
                    }
                }
                if let EclatError::Io(ref io_error) = error {
                    if io_error.kind() == std::io::ErrorKind::PermissionDenied {
                        return Err(error);
                    }
                }
                eprintln!(
                    "[Éclat] Base de données illisible, sauvegarde puis recréation : {error}"
                );
                quarantine_database(&paths, stamp);
                Database::open(paths.db_file()).map_err(|_| {
                    EclatError::Internal(
                        "La base de données est illisible et n'a pas pu être réparée automatiquement."
                            .to_string(),
                    )
                })?
            }
        };
        // Les sessions ouvertes par un launcher fermé pendant une partie sont
        // clôturées avec la dernière activité réelle. Celles dont le processus
        // Java vit encore restent ouvertes : un thread les surveille pour les
        // clôturer quand le jeu se termine.
        let alive_sessions = match core_stats::reconcile_open_sessions(&db, &paths) {
            Ok(alive) => alive,
            Err(error) => {
                eprintln!("[Éclat] Sessions de jeu ouvertes non réconciliées : {error}");
                Vec::new()
            }
        };
        if !alive_sessions.is_empty() {
            let watch_paths = paths.clone();
            let watch_db = db.clone();
            let _ = std::thread::Builder::new()
                .name("eclat-session-watch".to_string())
                .spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    match core_stats::reconcile_open_sessions(&watch_db, &watch_paths) {
                        Ok(alive) if alive.is_empty() => break,
                        Ok(_) => {}
                        Err(error) => {
                            eprintln!("[Éclat] Suivi des sessions de jeu : {error}");
                            break;
                        }
                    }
                });
        }
        let settings_store = SettingsStore::new(&db);
        let mut settings = match settings_store.load() {
            Ok(settings) => settings,
            Err(error) => {
                eprintln!(
                    "[Éclat] Réglages illisibles, retour aux valeurs par défaut : {error}"
                );
                let defaults = Settings::default();
                let _ = settings_store.save(&defaults);
                defaults
            }
        };

        let repo = ProfileRepo::new(&db);
        let default_profile = repo.ensure_default()?;
        let needs_active_profile = match settings.active_profile_id.as_deref() {
            Some(id) => repo.get(id).is_err(),
            None => true,
        };
        if needs_active_profile {
            settings.active_profile_id = Some(default_profile.id);
            let _ = settings_store.save(&settings);
        }

        Ok(Self {
            paths,
            db,
            jobs: JobManager::default(),
            data_lock: tokio::sync::Mutex::new(()),
            update_lock: tokio::sync::Mutex::new(()),
        })
    }
}
