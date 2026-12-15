use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EclatError {
    #[error("Erreur de fichier : {0}")]
    Io(#[from] std::io::Error),

    #[error("Erreur de base de données : {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Données JSON invalides : {0}")]
    Json(#[from] serde_json::Error),

    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    NotFound(String),

    #[error("{0}")]
    Cancelled(String),

    #[error("{0}")]
    Internal(String),
}

impl EclatError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "IO_ERROR",
            Self::Database(_) => "DB_ERROR",
            Self::Json(_) => "JSON_ERROR",
            Self::Validation(_) => "VALIDATION_ERROR",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Cancelled(_) => "CANCELLED",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }
}

/// Error shape returned to the interface. Technical details stay in `details`
/// and are never shown as the main message.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: String,
    pub message: String,
    pub details: Option<String>,
}

impl From<EclatError> for CommandError {
    fn from(error: EclatError) -> Self {
        let code = error.code().to_string();
        match error {
            EclatError::Validation(message) => Self {
                code,
                message,
                details: None,
            },
            EclatError::NotFound(message) => Self {
                code,
                message,
                details: None,
            },
            EclatError::Cancelled(message) => Self {
                code,
                message,
                details: None,
            },
            EclatError::Json(error) => Self {
                code: "JSON_ERROR".to_string(),
                message: "Les données locales sont illisibles.".to_string(),
                details: Some(error.to_string()),
            },
            EclatError::Io(error) => Self {
                code: "IO_ERROR".to_string(),
                message: "Un fichier local n'a pas pu être lu ou écrit.".to_string(),
                details: Some(error.to_string()),
            },
            EclatError::Database(error) => Self {
                code: "DB_ERROR".to_string(),
                message: "La base de données locale n'a pas pu être lue.".to_string(),
                details: Some(error.to_string()),
            },
            EclatError::Internal(message) => Self {
                code: "INTERNAL_ERROR".to_string(),
                message,
                details: None,
            },
        }
    }
}
