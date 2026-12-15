pub mod db;
pub mod error;
pub mod paths;
pub mod settings;
pub mod versions;

pub const APP_NAME: &str = "Éclat Launcher";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PHASE: &str = "Phase 0";
