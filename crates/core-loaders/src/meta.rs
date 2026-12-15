use core_profiles::model::LoaderKind;
use eclat_core::{error::EclatError, paths::validate_file_component};
use serde::{Deserialize, Serialize};

pub const FABRIC_META_BASE: &str = "https://meta.fabricmc.net/v2";
pub const QUILT_META_BASE: &str = "https://meta.quiltmc.org/v3";

/// Une version de loader proposée par le service de métadonnées officiel.
/// `stable` reste optionnel : Quilt ne publie pas ce drapeau, et le launcher
/// n'invente jamais une stabilité qu'il ne peut pas lire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderVersion {
    pub version: String,
    pub stable: Option<bool>,
}

pub fn is_supported(loader: LoaderKind) -> bool {
    matches!(loader, LoaderKind::Fabric | LoaderKind::Quilt)
}

pub fn meta_base(loader: LoaderKind) -> Result<&'static str, EclatError> {
    match loader {
        LoaderKind::Fabric => Ok(FABRIC_META_BASE),
        LoaderKind::Quilt => Ok(QUILT_META_BASE),
        other => Err(EclatError::Validation(format!(
            "Le loader {} n'est pas encore pris en charge. Seuls Fabric et Quilt le sont.",
            loader_label(other)
        ))),
    }
}

pub fn loader_label(loader: LoaderKind) -> &'static str {
    match loader {
        LoaderKind::Vanilla => "Vanilla",
        LoaderKind::Fabric => "Fabric",
        LoaderKind::Forge => "Forge",
        LoaderKind::NeoForge => "NeoForge",
        LoaderKind::Quilt => "Quilt",
    }
}

/// Encode a single path segment. Version ids can contain spaces or parentheses
/// and must never alter the URL structure.
fn encode_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        let allowed = byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'~');
        if allowed {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

pub async fn fetch_json(
    client: &reqwest::Client,
    url: &str,
) -> Result<serde_json::Value, EclatError> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| EclatError::Internal(format!("Réseau : {error}")))?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(EclatError::NotFound(format!(
            "Le serveur de métadonnées n'a pas de réponse pour {url}."
        )));
    }
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Le serveur de métadonnées a répondu {} pour {url}.",
            status.as_u16()
        )));
    }
    response.json::<serde_json::Value>().await.map_err(|error| {
        EclatError::Internal(format!("Réponse de métadonnées illisible : {error}"))
    })
}

pub async fn fetch_loader_versions(
    client: &reqwest::Client,
    loader: LoaderKind,
    mc_version: &str,
    base_url: Option<&str>,
) -> Result<Vec<LoaderVersion>, EclatError> {
    validate_file_component(mc_version.trim())?;
    let base = base_url.unwrap_or(meta_base(loader)?);
    let url = format!(
        "{}/versions/loader/{}",
        base.trim_end_matches('/'),
        encode_segment(mc_version.trim())
    );
    let value = fetch_json(client, &url).await?;
    let entries = value.as_array().ok_or_else(|| {
        EclatError::Internal("La liste des versions du loader est illisible.".to_string())
    })?;

    let mut versions = Vec::new();
    for entry in entries {
        let parsed = match loader {
            LoaderKind::Fabric => entry.get("loader").and_then(|loader| {
                let version = loader.get("version")?.as_str()?.to_string();
                let stable = loader.get("stable").and_then(|value| value.as_bool());
                Some(LoaderVersion { version, stable })
            }),
            // Quilt range l'entrée sous `loader`, comme Fabric, mais ne
            // publie pas le drapeau `stable`. Le format plat reste accepté.
            LoaderKind::Quilt => {
                let source = entry.get("loader").unwrap_or(entry);
                source
                    .get("version")
                    .and_then(|value| value.as_str())
                    .map(|version| LoaderVersion {
                        version: version.to_string(),
                        stable: source.get("stable").and_then(|value| value.as_bool()),
                    })
            }
            _ => None,
        };
        if let Some(parsed) = parsed {
            if !parsed.version.trim().is_empty() && !versions.contains(&parsed) {
                versions.push(parsed);
            }
        }
    }

    if versions.is_empty() {
        return Err(EclatError::NotFound(format!(
            "Aucune version de {} n'est disponible pour Minecraft {mc_version}.",
            loader_label(loader)
        )));
    }
    Ok(versions)
}

/// Choisit la première version stable, sinon la première version publiée.
/// Les services renvoient déjà la plus récente en tête.
pub fn pick_loader_version(versions: &[LoaderVersion]) -> Option<&LoaderVersion> {
    versions
        .iter()
        .find(|version| version.stable == Some(true))
        .or_else(|| versions.first())
}

pub async fn fetch_loader_profile(
    client: &reqwest::Client,
    loader: LoaderKind,
    mc_version: &str,
    loader_version: &str,
    base_url: Option<&str>,
) -> Result<serde_json::Value, EclatError> {
    validate_file_component(mc_version.trim())?;
    validate_file_component(loader_version.trim())?;
    let base = base_url.unwrap_or(meta_base(loader)?);
    let url = format!(
        "{}/versions/loader/{}/{}/profile/json",
        base.trim_end_matches('/'),
        encode_segment(mc_version.trim()),
        encode_segment(loader_version.trim())
    );
    fetch_json(client, &url).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_unsafe_segments() {
        assert_eq!(encode_segment("26.4"), "26.4");
        assert_eq!(
            encode_segment("1.14 Pre-Release 5"),
            "1.14%20Pre-Release%205"
        );
        assert_eq!(encode_segment("a/b"), "a%2Fb");
    }

    #[test]
    fn picks_the_first_stable_version() {
        let versions = vec![
            LoaderVersion {
                version: "0.18.0".to_string(),
                stable: Some(false),
            },
            LoaderVersion {
                version: "0.17.2".to_string(),
                stable: Some(true),
            },
            LoaderVersion {
                version: "0.17.1".to_string(),
                stable: Some(true),
            },
        ];
        assert_eq!(
            pick_loader_version(&versions).map(|version| version.version.as_str()),
            Some("0.17.2")
        );
    }

    #[test]
    fn falls_back_to_the_first_version_when_stability_is_unknown() {
        let versions = vec![LoaderVersion {
            version: "0.27.0".to_string(),
            stable: None,
        }];
        assert_eq!(
            pick_loader_version(&versions).map(|version| version.version.as_str()),
            Some("0.27.0")
        );
    }

    #[test]
    fn rejects_unsupported_loaders_with_a_clear_message() {
        let error = meta_base(LoaderKind::Forge).expect_err("forge");
        assert!(error.to_string().contains("Forge"));
        assert!(!is_supported(LoaderKind::Forge));
        assert!(!is_supported(LoaderKind::NeoForge));
        assert!(is_supported(LoaderKind::Fabric));
        assert!(is_supported(LoaderKind::Quilt));
    }
}
