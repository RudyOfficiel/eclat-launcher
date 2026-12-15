pub mod install;
pub mod launch;
pub mod manifest;
pub mod maven;
pub mod rules;
pub mod version;

use eclat_core::error::EclatError;
use sha1::{Digest, Sha1};

pub fn http_client() -> Result<reqwest::Client, EclatError> {
    reqwest::Client::builder()
        .user_agent(downloader::USER_AGENT)
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|error| EclatError::Internal(format!("Client HTTP invalide : {error}")))
}

pub async fn fetch_bytes(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, EclatError> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| EclatError::Internal(format!("Réseau : {error}")))?;
    if !response.status().is_success() {
        return Err(EclatError::Internal(format!(
            "Le serveur a répondu {} pour {url}.",
            response.status().as_u16()
        )));
    }
    response
        .bytes()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| EclatError::Internal(format!("Lecture réseau : {error}")))
}

pub fn verify_sha1(bytes: &[u8], expected: &str) -> Result<(), EclatError> {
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
