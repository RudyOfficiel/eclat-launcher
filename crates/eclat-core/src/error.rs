use serde::Serialize;
use std::io::ErrorKind;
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

const MEMORY_MESSAGE: &str = "Pas assez de mémoire pour continuer. Ferme des applications ouvertes, réduis la RAM du profil dans Profils, puis réessaie.";
const DISK_MESSAGE: &str =
    "Pas assez d'espace disque. Libère de la place sur le disque, puis réessaie.";
const PERMISSION_MESSAGE: &str = "Windows a refusé l'accès à un fichier nécessaire. Ferme le programme qui l'utilise ou vérifie les droits, puis réessaie.";
const MISSING_FILE_MESSAGE: &str = "Un fichier nécessaire est introuvable. Vérifie que la version est bien installée et que Java est présent, puis réessaie.";
const NETWORK_MESSAGE: &str =
    "Impossible de joindre le serveur. Vérifie ta connexion Internet, puis réessaie.";
const SYSTEM_MESSAGE: &str = "Une erreur système est survenue pendant l'opération. Vérifie l'espace disque et les droits, puis réessaie.";

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn disk_full_io(error: &std::io::Error) -> bool {
    let raw = error.raw_os_error();
    #[cfg(windows)]
    let raw_match = matches!(raw, Some(39) | Some(112));
    #[cfg(not(windows))]
    let raw_match = raw == Some(28);
    raw_match
        || contains_any(
            &error.to_string().to_lowercase(),
            &["no space left", "disk full", "not enough space on the disk"],
        )
}

fn friendly_io(error: &std::io::Error) -> String {
    let lower = error.to_string().to_lowercase();
    if matches!(error.kind(), ErrorKind::OutOfMemory)
        || contains_any(
            &lower,
            &[
                "out of memory",
                "not enough memory",
                "cannot allocate memory",
                "memory allocation",
            ],
        )
    {
        return MEMORY_MESSAGE.to_string();
    }
    if disk_full_io(error) {
        return DISK_MESSAGE.to_string();
    }
    match error.kind() {
        ErrorKind::PermissionDenied => PERMISSION_MESSAGE.to_string(),
        ErrorKind::NotFound => MISSING_FILE_MESSAGE.to_string(),
        ErrorKind::ConnectionRefused
        | ErrorKind::ConnectionReset
        | ErrorKind::ConnectionAborted
        | ErrorKind::TimedOut
        | ErrorKind::AddrNotAvailable => NETWORK_MESSAGE.to_string(),
        _ => "Un fichier n'a pas pu être lu ou écrit. Vérifie l'espace disque et les droits, puis réessaie.".to_string(),
    }
}

fn friendly_internal(message: &str) -> String {
    let lower = message.to_lowercase();
    if contains_any(
        &lower,
        &[
            "outofmemoryerror",
            "out of memory",
            "java heap space",
            "could not reserve enough space",
            "insufficient memory",
            "not enough memory",
            "pas assez de mémoire",
            "allocation failed",
            "cannot allocate memory",
        ],
    ) {
        return MEMORY_MESSAGE.to_string();
    }
    if contains_any(
        &lower,
        &[
            "os error 112",
            "os error 39",
            "os error 28",
            "no space left",
            "disk full",
            "not enough space",
        ],
    ) {
        return DISK_MESSAGE.to_string();
    }
    if contains_any(
        &lower,
        &[
            "os error 5",
            "access is denied",
            "permission denied",
            "accès refusé",
            "operation not permitted",
        ],
    ) {
        return PERMISSION_MESSAGE.to_string();
    }
    if contains_any(
        &lower,
        &[
            "os error 2",
            "os error 3",
            "no such file or directory",
            "cannot find the file",
            "cannot find the path",
        ],
    ) {
        return MISSING_FILE_MESSAGE.to_string();
    }
    if contains_any(
        &lower,
        &["a répondu 429", "trop de requêtes", "too many requests"],
    ) {
        return "Le serveur a reçu trop de demandes. Patiente une minute, puis réessaie."
            .to_string();
    }
    if contains_any(&lower, &["a répondu 404", "status 404", "not found"]) {
        return "Le fichier demandé est introuvable sur le serveur. Vérifie la version ou le mod, puis réessaie.".to_string();
    }
    if contains_any(
        &lower,
        &[
            "réseau",
            "error sending request",
            "dns error",
            "tcp connect",
            "connection refused",
            "connection reset",
            "connect error",
            "timed out",
            "network is unreachable",
            "failed to lookup address",
            "a répondu 5",
            "status 5",
        ],
    ) {
        return NETWORK_MESSAGE.to_string();
    }
    if lower.contains("os error") {
        return SYSTEM_MESSAGE.to_string();
    }
    message.to_string()
}

/// Message lisible par un joueur : jamais de code technique brut comme
/// « os error 112 » ou « -2 ». Les détails techniques restent dans `details`.
pub fn friendly_message(error: &EclatError) -> String {
    match error {
        EclatError::Validation(message)
        | EclatError::NotFound(message)
        | EclatError::Cancelled(message) => message.clone(),
        EclatError::Json(_) => {
            "Les données locales sont illisibles. Un fichier de configuration ou une sauvegarde est abîmé.".to_string()
        }
        EclatError::Database(_) => {
            "La base de données locale n'a pas pu être lue. Redémarre Éclat Launcher ; si le problème persiste, vérifie l'espace disque.".to_string()
        }
        EclatError::Io(error) => friendly_io(error),
        EclatError::Internal(message) => friendly_internal(message),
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
            EclatError::Validation(message)
            | EclatError::NotFound(message)
            | EclatError::Cancelled(message) => Self {
                code,
                message,
                details: None,
            },
            EclatError::Json(error) => Self {
                code: "JSON_ERROR".to_string(),
                message: "Les données locales sont illisibles. Un fichier de configuration ou une sauvegarde est abîmé.".to_string(),
                details: Some(error.to_string()),
            },
            EclatError::Io(error) => {
                let details = error.to_string();
                Self {
                    code: "IO_ERROR".to_string(),
                    message: friendly_io(&error),
                    details: Some(details),
                }
            }
            EclatError::Database(error) => Self {
                code: "DB_ERROR".to_string(),
                message: "La base de données locale n'a pas pu être lue. Redémarre Éclat Launcher ; si le problème persiste, vérifie l'espace disque.".to_string(),
                details: Some(error.to_string()),
            },
            EclatError::Internal(message) => {
                let friendly = friendly_internal(&message);
                let details = if friendly != message {
                    Some(message)
                } else {
                    None
                };
                Self {
                    code: "INTERNAL_ERROR".to_string(),
                    message: friendly,
                    details,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_raw_os_codes_behind_clear_messages() {
        #[cfg(windows)]
        let disk = std::io::Error::from_raw_os_error(112);
        #[cfg(not(windows))]
        let disk = std::io::Error::from_raw_os_error(28);
        let message = friendly_message(&EclatError::Io(disk));
        assert!(message.contains("espace disque"), "{message}");

        let permission = friendly_message(&EclatError::Io(std::io::Error::from(
            ErrorKind::PermissionDenied,
        )));
        assert!(permission.contains("refusé l'accès"), "{permission}");

        let missing = friendly_message(&EclatError::Io(std::io::Error::from(ErrorKind::NotFound)));
        assert!(missing.contains("introuvable"), "{missing}");

        let memory = friendly_message(&EclatError::Internal(
            "Impossible de démarrer Java : Could not reserve enough space for object heap (os error 12)"
                .to_string(),
        ));
        assert!(memory.contains("Pas assez de mémoire"), "{memory}");
        assert!(!memory.contains("os error"), "{memory}");

        let network = friendly_message(&EclatError::Internal(
            "Réseau Modrinth : error sending request for url (https://api.modrinth.com)"
                .to_string(),
        ));
        assert!(network.contains("connexion Internet"), "{network}");

        let missing_file = friendly_message(&EclatError::Internal(
            "Impossible de démarrer Java : Le fichier spécifié est introuvable. (os error 2)"
                .to_string(),
        ));
        assert!(missing_file.contains("introuvable"), "{missing_file}");
        assert!(!missing_file.contains("os error"), "{missing_file}");

        let unknown_os = friendly_message(&EclatError::Internal(
            "Le dossier n'a pas pu être supprimé (os error 123)".to_string(),
        ));
        assert!(!unknown_os.contains("os error"), "{unknown_os}");
    }

    #[test]
    fn keeps_user_validation_messages_unchanged() {
        let error = EclatError::Validation("Le nom du profil est obligatoire.".to_string());
        assert_eq!(
            friendly_message(&error),
            "Le nom du profil est obligatoire."
        );
        let command = CommandError::from(error);
        assert_eq!(command.message, "Le nom du profil est obligatoire.");
        assert!(command.details.is_none());
    }

    #[test]
    fn command_error_keeps_technical_details_private() {
        let command = CommandError::from(EclatError::Io(std::io::Error::from(
            ErrorKind::PermissionDenied,
        )));
        assert!(command.message.contains("refusé l'accès"));
        assert!(!command.message.contains("os error"));
        assert!(command.details.is_some());
        assert_eq!(command.code, "IO_ERROR");
    }
}
