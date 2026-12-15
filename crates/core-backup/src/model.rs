use serde::{Deserialize, Serialize};

/// Name of the manifest stored at the root of every backup archive. A zip
/// without it is not an Éclat backup and must never be restored.
pub const MANIFEST_NAME: &str = "eclat-backup.json";
pub const APP_TAG: &str = "eclat-launcher";
pub const FORMAT_VERSION: u32 = 1;

/// Origin of a backup. The kind is shown in the interface and stored in the
/// archive manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackupKind {
    Manual,
    Automatic,
    BeforeRestore,
}

impl BackupKind {
    /// Short suffix used in the file name. ASCII only, so Windows and the
    /// archive tools never meet an encoding problem.
    pub fn file_suffix(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Automatic => "auto",
            Self::BeforeRestore => "before-restore",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Manual => "Manuelle",
            Self::Automatic => "Automatique",
            Self::BeforeRestore => "Avant restauration",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub format: u32,
    pub app: String,
    pub app_version: String,
    pub profile_id: String,
    pub profile_name: String,
    pub mc_version: String,
    pub loader: String,
    pub created_at: String,
    pub kind: BackupKind,
}

/// Description of one archive on disk. `size_bytes` is the real file size,
/// never an estimate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub id: String,
    pub profile_id: String,
    pub profile_name: String,
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub created_at: String,
    pub kind: BackupKind,
    pub mc_version: String,
}

/// Result of a restore. `safety_backup_id` is `None` only when the instance
/// had nothing to protect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub restored_files: usize,
    pub safety_backup_id: Option<String>,
}
