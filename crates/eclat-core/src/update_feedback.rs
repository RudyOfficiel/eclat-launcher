//! Messages lisibles pour la mise à jour du launcher.
//!
//! Les erreurs du plugin de mise à jour viennent de couches réseau et HTTP :
//! elles ne doivent jamais arriver telles quelles dans l'interface.

const CONTACT_MESSAGE: &str =
    "Impossible de contacter GitHub pour la mise à jour. Vérifie ta connexion Internet, puis réessaie.";
const RELEASE_NOT_FOUND_MESSAGE: &str = "Aucune mise à jour n'est publiée pour le moment.";
const RELEASE_GONE_MESSAGE: &str =
    "La mise à jour n'est plus disponible sur GitHub. Réessaie dans un instant.";
const SIGNATURE_MESSAGE: &str =
    "La signature de la mise à jour n'est pas valide. Télécharge la nouvelle version depuis la page GitHub d'Éclat Launcher.";
const RATE_LIMIT_MESSAGE: &str =
    "GitHub limite temporairement les demandes de mise à jour. Patiente quelques minutes, puis réessaie.";
const SERVER_MESSAGE: &str =
    "GitHub rencontre un problème temporaire. Réessaie la mise à jour dans quelques minutes.";
const SECURE_CONNECTION_MESSAGE: &str =
    "La connexion sécurisée avec GitHub n'a pas pu être établie. Vérifie ta connexion, la date et l'heure de ton PC, puis réessaie.";
const DISK_MESSAGE: &str =
    "Pas assez d'espace disque pour télécharger la mise à jour. Libère de la place, puis réessaie.";
const PERMISSION_MESSAGE: &str =
    "Windows a refusé l'accès pendant la mise à jour. Ferme les autres fenêtres d'Éclat Launcher, puis réessaie.";
const INSTALL_FALLBACK_MESSAGE: &str =
    "L'installation de la mise à jour n'a pas pu démarrer. Ferme Éclat Launcher, puis relance-le et réessaie.";
const CHECK_FALLBACK_MESSAGE: &str =
    "La vérification des mises à jour a échoué. Vérifie ta connexion Internet, puis réessaie.";

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

/// Transforme une erreur technique de mise à jour en phrase compréhensible.
/// `installing` distingue le téléchargement / l'installation de la simple
/// vérification.
pub fn friendly_update_error(raw: &str, installing: bool) -> String {
    let lower = raw.to_lowercase();

    if contains_any(
        &lower,
        &[
            "minisign",
            "signature",
            "signedversionmismatch",
            "signed version",
            "does not specify the version",
            "requiresignedversion",
            "could not be decoded",
            "invalid base64",
        ],
    ) {
        return SIGNATURE_MESSAGE.to_string();
    }

    if contains_any(
        &lower,
        &["certificate", "tls", "ssl", "handshake", "invalid peer"]
    ) {
        return SECURE_CONNECTION_MESSAGE.to_string();
    }

    if contains_any(
        &lower,
        &["403", "429", "rate limit", "too many requests", "forbidden"]
    ) {
        return RATE_LIMIT_MESSAGE.to_string();
    }

    if contains_any(
        &lower,
        &["500", "502", "503", "504", "bad gateway", "service unavailable", "internal server error"]
    ) {
        return SERVER_MESSAGE.to_string();
    }

    if contains_any(
        &lower,
        &[
            "no space left",
            "disk full",
            "not enough space",
            "os error 112",
            "os error 39",
            "os error 28",
        ],
    ) {
        return DISK_MESSAGE.to_string();
    }

    if contains_any(
        &lower,
        &[
            "access is denied",
            "permission denied",
            "operation not permitted",
            "os error 5",
            "uac",
            "elevation",
        ],
    ) {
        return PERMISSION_MESSAGE.to_string();
    }

    if contains_any(
        &lower,
        &[
            "404",
            "not found",
            "release not found",
            "could not fetch a valid release json",
        ],
    ) {
        return if installing {
            RELEASE_GONE_MESSAGE.to_string()
        } else {
            RELEASE_NOT_FOUND_MESSAGE.to_string()
        };
    }

    if contains_any(
        &lower,
        &[
            "error sending request",
            "dns error",
            "tcp connect",
            "connection refused",
            "connection reset",
            "connect error",
            "timed out",
            "timeout",
            "network is unreachable",
            "failed to lookup address",
            "reqwest",
            "network",
            "offline",
        ],
    ) {
        return CONTACT_MESSAGE.to_string();
    }

    if installing {
        INSTALL_FALLBACK_MESSAGE.to_string()
    } else {
        CHECK_FALLBACK_MESSAGE.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_network_failures_without_raw_urls() {
        let message = friendly_update_error(
            "error sending request for url (https://github.com/RudyOfficiel/eclat-launcher/releases/latest/download/latest.json)",
            false,
        );
        assert!(message.contains("connexion Internet"), "{message}");
        assert!(!message.contains("https://"), "{message}");
    }

    #[test]
    fn explains_missing_release() {
        let message = friendly_update_error(
            "Could not fetch a valid release JSON from the remote",
            false,
        );
        assert!(message.contains("Aucune mise à jour"), "{message}");
        let gone = friendly_update_error("HTTP status 404", true);
        assert!(gone.contains("plus disponible"), "{gone}");
    }

    #[test]
    fn explains_invalid_signature_and_permission() {
        let signature = friendly_update_error("minisign verification failed", true);
        assert!(signature.contains("signature"), "{signature}");
        let access = friendly_update_error("Access is denied. (os error 5)", true);
        assert!(access.contains("Windows a refusé l'accès"), "{access}");
    }

    #[test]
    fn does_not_call_every_verify_error_a_signature_error() {
        let tls = friendly_update_error(
            "error sending request: invalid peer certificate: UnknownIssuer (verify failed)",
            false,
        );
        assert!(tls.contains("connexion sécurisée"), "{tls}");
        assert!(!tls.contains("signature"), "{tls}");
        let mismatch = friendly_update_error(
            "SignedVersionMismatch { signed: \"0.4.1\", announced: \"0.4.3\" }",
            true,
        );
        assert!(mismatch.contains("signature"), "{mismatch}");
        let limited = friendly_update_error("HTTP status 403 Forbidden", false);
        assert!(limited.contains("limite temporairement"), "{limited}");
        let server = friendly_update_error("HTTP status 503 Service Unavailable", false);
        assert!(server.contains("problème temporaire"), "{server}");
    }

    #[test]
    fn falls_back_to_action_specific_message() {
        let install = friendly_update_error("unknown installer failure", true);
        assert!(install.contains("installation"), "{install}");
        let check = friendly_update_error("unknown verifier failure", false);
        assert!(
            check
                .to_lowercase()
                .contains("vérification des mises à jour"),
            "{check}"
        );
    }
}
