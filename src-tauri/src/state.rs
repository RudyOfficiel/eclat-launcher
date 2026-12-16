use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use core_profiles::repo::ProfileRepo;
use eclat_core::{db::Database, error::EclatError, paths::AppPaths, settings::SettingsStore};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub struct JobHandle {
    pub cancel: CancellationToken,
    pub pid: Arc<Mutex<Option<u32>>>,
}

#[derive(Default)]
pub struct JobManager {
    jobs: Mutex<HashMap<String, JobHandle>>,
}

impl JobManager {
    pub fn create(&self) -> (String, CancellationToken, Arc<Mutex<Option<u32>>>) {
        let id = Uuid::new_v4().to_string();
        let cancel = CancellationToken::new();
        let pid = Arc::new(Mutex::new(None));
        let mut jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.insert(
            id.clone(),
            JobHandle {
                cancel: cancel.clone(),
                pid: Arc::clone(&pid),
            },
        );
        (id, cancel, pid)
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
}

impl AppState {
    pub fn bootstrap() -> Result<Self, EclatError> {
        let paths = AppPaths::resolve()?;
        paths.ensure()?;

        let db = Database::open(paths.db_file())?;
        let settings_store = SettingsStore::new(&db);
        let mut settings = settings_store.load()?;

        let repo = ProfileRepo::new(&db);
        let default_profile = repo.ensure_default()?;
        let needs_active_profile = match settings.active_profile_id.as_deref() {
            Some(id) => repo.get(id).is_err(),
            None => true,
        };
        if needs_active_profile {
            settings.active_profile_id = Some(default_profile.id);
            settings_store.save(&settings)?;
        }

        Ok(Self {
            paths,
            db,
            jobs: JobManager::default(),
        })
    }
}
