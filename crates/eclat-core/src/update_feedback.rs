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
            "base64",
            "could not be decoded",
            "verify",
        ],
    ) {
        return SIGNATURE_MESSAGE.to_string();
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
