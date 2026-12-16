pub mod install;
pub mod launch;
pub mod manifest;
pub mod maven;
pub mod rules;
pub mod version;

use eclat_core::error::EclatError;
use sha1::{Digest, Sha1};

pub const MAX_JSON_BYTES: u64 = 32 * 1024 * 1024;

pub fn http_client() -> Result<reqwest::Client, EclatError> {
    reqwest::Client::builder()
        .user_agent(downloader::USER_AGENT)
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(120))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 8 {
                attempt.error("trop de redirections")
            } else if downloader::validate_download_url(attempt.url().as_str()).is_err() {
                attempt.error("redirection non sécurisée")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|error| EclatError::Internal(format!("Client HTTP invalide : {error}")))
}

pub fn is_valid_sha1_hex(value: &str) -> bool {
    value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit())
}

pub async fn fetch_bytes(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, EclatError> {
    fetch_bytes_with_limit(client, url, MAX_JSON_BYTES).await
}

pub async fn fetch_bytes_with_limit(
    client: &reqwest::Client,
    url: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, EclatError> {
    downloader::validate_download_url(url)?;
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| EclatError::Internal("Réseau : impossible de joindre le serveur.".to_string()))?;
    if !response.status().is_success() {
        return Err(EclatError::Internal(format!(
            "Le serveur a répondu {} pour cette demande.",
            response.status().as_u16()
        )));
    }
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes)
    {
        return Err(EclatError::Validation(
            "La réponse du serveur est trop volumineuse.".to_string(),
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| EclatError::Internal("Lecture réseau interrompue.".to_string()))?
    {
        if bytes.len() as u64 + chunk.len() as u64 > max_bytes {
            return Err(EclatError::Validation(
                "La réponse du serveur est trop volumineuse.".to_string(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub fn verify_sha1(bytes: &[u8], expected: &str) -> Result<(), EclatError> {
    if !is_valid_sha1_hex(expected) {
        return Err(EclatError::Validation(
            "L'empreinte SHA-1 annoncée par le serveur est invalide.".to_string(),
        ));
    }
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    let actual = hex::encode(hasher.finalize());
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(EclatError::Validation(
            "Un fichier Mojang ne correspond pas à son empreinte SHA-1.".to_string(),
        ))
    }
}
