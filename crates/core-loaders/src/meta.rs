use core_profiles::model::LoaderKind;
use eclat_core::{error::EclatError, paths::validate_file_component};
use serde::{Deserialize, Serialize};

pub const FABRIC_META_BASE: &str = "https://meta.fabricmc.net/v2";
pub const QUILT_META_BASE: &str = "https://meta.quiltmc.org/v3";
pub const FORGE_MAVEN_BASE: &str = "https://maven.minecraftforge.net";
pub const NEOFORGE_MAVEN_BASE: &str = "https://maven.neoforged.net/releases";

const FORGE_MAVEN_PATH: &str = "net/minecraftforge/forge";
const NEOFORGE_MAVEN_PATH: &str = "net/neoforged/neoforge";

/// Une version de loader proposée par le service officiel.
/// `stable` reste optionnel : Quilt ne publie pas ce drapeau, et le launcher
/// n'invente jamais une stabilité qu'il ne peut pas lire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderVersion {
    pub version: String,
    pub stable: Option<bool>,
}

pub fn is_supported(loader: LoaderKind) -> bool {
    !matches!(loader, LoaderKind::Vanilla)
}

pub fn meta_base(loader: LoaderKind) -> Result<&'static str, EclatError> {
    match loader {
        LoaderKind::Fabric => Ok(FABRIC_META_BASE),
        LoaderKind::Quilt => Ok(QUILT_META_BASE),
        other => Err(EclatError::Validation(format!(
            "Le loader {} utilise l'installateur officiel, pas le service de métadonnées.",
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

const MAX_METADATA_BYTES: u64 = 8 * 1024 * 1024;

async fn fetch_text(client: &reqwest::Client, url: &str) -> Result<String, EclatError> {
    downloader::validate_download_url(url)?;
    let mut response = client.get(url).send().await.map_err(|_| {
        EclatError::Internal(
            "Réseau : impossible de joindre le serveur de métadonnées.".to_string(),
        )
    })?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(EclatError::NotFound(
            "Le serveur de métadonnées n'a pas de réponse pour cette demande.".to_string(),
        ));
    }
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Le serveur de métadonnées a répondu {} pour cette demande.",
            status.as_u16()
        )));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_METADATA_BYTES)
    {
        return Err(EclatError::Validation(
            "La réponse du serveur de métadonnées est trop volumineuse.".to_string(),
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| {
        EclatError::Internal("Réponse de métadonnées interrompue.".to_string())
    })? {
        if bytes.len() as u64 + chunk.len() as u64 > MAX_METADATA_BYTES {
            return Err(EclatError::Validation(
                "La réponse du serveur de métadonnées est trop volumineuse.".to_string(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    String::from_utf8(bytes)
        .map_err(|_| EclatError::Internal("Réponse de métadonnées illisible.".to_string()))
}

pub async fn fetch_json(
    client: &reqwest::Client,
    url: &str,
) -> Result<serde_json::Value, EclatError> {
    let text = fetch_text(client, url).await?;
    serde_json::from_str(&text)
        .map_err(|_| EclatError::Internal("Réponse de métadonnées illisible.".to_string()))
}

fn maven_metadata_url(loader: LoaderKind, base_url: Option<&str>) -> Result<String, EclatError> {
    let (default_base, path) = match loader {
        LoaderKind::Forge => (FORGE_MAVEN_BASE, FORGE_MAVEN_PATH),
        LoaderKind::NeoForge => (NEOFORGE_MAVEN_BASE, NEOFORGE_MAVEN_PATH),
        other => {
            return Err(EclatError::Validation(format!(
                "Le loader {} n'utilise pas de dépôt Maven.",
                loader_label(other)
            )))
        }
    };
    let base = base_url.unwrap_or(default_base).trim_end_matches('/');
    Ok(format!("{base}/{path}/maven-metadata.xml"))
}

fn split_numeric(part: &str) -> (u64, &str) {
    let end = part
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(part.len());
    let number = part[..end].parse::<u64>().unwrap_or(0);
    (number, &part[end..])
}

/// Compare deux numéros de version en lisant les segments numériques.
/// Les suffixes (`-beta`, `+snapshot`) restent comparés après le nombre.
fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    let left_parts: Vec<&str> = left.split(['.', '-', '+']).collect();
    let right_parts: Vec<&str> = right.split(['.', '-', '+']).collect();
    for (left_part, right_part) in left_parts.iter().zip(right_parts.iter()) {
        let (left_number, left_suffix) = split_numeric(left_part);
        let (right_number, right_suffix) = split_numeric(right_part);
        match left_number
            .cmp(&right_number)
            .then_with(|| left_suffix.cmp(right_suffix))
        {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    left_parts.len().cmp(&right_parts.len())
}

/// NeoForge suit deux schémas : `21.1.268` pour Minecraft 1.21.1 (et `21.0.x`
/// pour 1.21), puis `26.4.0.x` pour Minecraft 26.4.
fn neoforge_matches_mc(version: &str, mc_version: &str) -> bool {
    if version.starts_with(&format!("{mc_version}.")) {
        return true;
    }
    if let Some(rest) = mc_version.strip_prefix("1.") {
        let prefix = if rest.contains('.') {
            rest.to_string()
        } else {
            format!("{rest}.0")
        };
        return version.starts_with(&format!("{prefix}."));
    }
    false
}

fn parse_maven_versions(loader: LoaderKind, xml: &str, mc_version: &str) -> Vec<LoaderVersion> {
    let mut versions = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<version>") {
        let after = &rest[start + "<version>".len()..];
        let Some(end) = after.find("</version>") else {
            break;
        };
        let value = after[..end].trim();
        rest = &after[end + "</version>".len()..];
        if value.is_empty() || value.contains('/') || value.contains('\\') {
            continue;
        }
        let matched = match loader {
            LoaderKind::Forge => value.strip_prefix(&format!("{mc_version}-")),
            LoaderKind::NeoForge => neoforge_matches_mc(value, mc_version).then_some(value),
            _ => None,
        };
        let Some(version) = matched.filter(|version| !version.is_empty()) else {
            continue;
        };
        let stable = loader == LoaderKind::Forge
            || !(version.contains("-beta")
                || version.contains("-alpha")
                || version.contains("-pre"));
        let entry = LoaderVersion {
            version: version.to_string(),
            stable: Some(stable),
        };
        if !versions.contains(&entry) {
            versions.push(entry);
        }
    }
    versions.sort_by(|left, right| compare_versions(&right.version, &left.version));
    versions
}

pub async fn fetch_loader_versions(
    client: &reqwest::Client,
    loader: LoaderKind,
    mc_version: &str,
    base_url: Option<&str>,
) -> Result<Vec<LoaderVersion>, EclatError> {
    validate_file_component(mc_version.trim())?;
    let mc_version = mc_version.trim();

    if matches!(loader, LoaderKind::Forge | LoaderKind::NeoForge) {
        let url = maven_metadata_url(loader, base_url)?;
        let xml = fetch_text(client, &url).await?;
        let versions = parse_maven_versions(loader, &xml, mc_version);
        if versions.is_empty() {
            return Err(EclatError::NotFound(format!(
                "Aucune version de {} n'est disponible pour Minecraft {mc_version}.",
                loader_label(loader)
            )));
        }
        return Ok(versions);
    }

    let base = base_url.unwrap_or(meta_base(loader)?);
    let url = format!(
        "{}/versions/loader/{}",
        base.trim_end_matches('/'),
        encode_segment(mc_version)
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

/// URL de l'installateur officiel Java de Forge ou NeoForge.
pub fn installer_url(
    loader: LoaderKind,
    mc_version: &str,
    loader_version: &str,
) -> Result<String, EclatError> {
    let mc_version = mc_version.trim();
    let loader_version = loader_version.trim();
    validate_file_component(loader_version)?;
    match loader {
        LoaderKind::Forge => {
            validate_file_component(mc_version)?;
            let full = format!("{mc_version}-{loader_version}");
            Ok(format!(
                "{FORGE_MAVEN_BASE}/{FORGE_MAVEN_PATH}/{full}/forge-{full}-installer.jar"
            ))
        }
        LoaderKind::NeoForge => Ok(format!(
            "{NEOFORGE_MAVEN_BASE}/{NEOFORGE_MAVEN_PATH}/{loader_version}/neoforge-{loader_version}-installer.jar"
        )),
        other => Err(EclatError::Validation(format!(
            "Le loader {} n'utilise pas d'installateur Java.",
            loader_label(other)
        ))),
    }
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
    fn supports_every_mod_loader() {
        assert!(is_supported(LoaderKind::Fabric));
        assert!(is_supported(LoaderKind::Quilt));
        assert!(is_supported(LoaderKind::Forge));
        assert!(is_supported(LoaderKind::NeoForge));
        assert!(!is_supported(LoaderKind::Vanilla));
        let error = meta_base(LoaderKind::Forge).expect_err("forge");
        assert!(error.to_string().contains("installateur"));
    }

    #[test]
    fn parses_forge_maven_metadata_for_the_requested_version() {
        let xml = r#"<metadata>
          <versioning>
            <versions>
              <version>1.20.1-47.4.29</version>
              <version>26.4-67.0.0</version>
              <version>26.4-67.0.5</version>
              <version>26.3-66.1.12</version>
              <version>26.4-67.0.2</version>
            </versions>
          </versioning>
        </metadata>"#;
        let versions = parse_maven_versions(LoaderKind::Forge, xml, "26.4");
        let strings: Vec<&str> = versions.iter().map(|v| v.version.as_str()).collect();
        assert_eq!(strings, vec!["67.0.5", "67.0.2", "67.0.0"]);
        assert!(versions.iter().all(|version| version.stable == Some(true)));
    }

    #[test]
    fn parses_neoforge_metadata_for_year_and_legacy_schemes() {
        let xml = r#"<metadata>
          <versioning>
            <versions>
              <version>21.0.167</version>
              <version>21.1.268</version>
              <version>21.1.9</version>
              <version>26.4.0.33-beta</version>
              <version>26.4.0.34-beta</version>
              <version>26.3.0.1-beta</version>
            </versions>
          </versioning>
        </metadata>"#;
        let legacy = parse_maven_versions(LoaderKind::NeoForge, xml, "1.21.1");
        assert_eq!(
            legacy
                .iter()
                .map(|v| v.version.as_str())
                .collect::<Vec<_>>(),
            vec!["21.1.268", "21.1.9"]
        );
        let wrapped = parse_maven_versions(LoaderKind::NeoForge, xml, "1.21");
        assert_eq!(
            wrapped
                .iter()
                .map(|v| v.version.as_str())
                .collect::<Vec<_>>(),
            vec!["21.0.167"]
        );
        let current = parse_maven_versions(LoaderKind::NeoForge, xml, "26.4");
        assert_eq!(
            current
                .iter()
                .map(|v| v.version.as_str())
                .collect::<Vec<_>>(),
            vec!["26.4.0.34-beta", "26.4.0.33-beta"]
        );
        assert!(current.iter().all(|version| version.stable == Some(false)));
        assert_eq!(
            pick_loader_version(&current).map(|v| v.version.as_str()),
            Some("26.4.0.34-beta")
        );
    }

    #[test]
    fn builds_official_installer_urls() {
        assert_eq!(
            installer_url(LoaderKind::Forge, "26.4", "67.0.5").expect("forge"),
            "https://maven.minecraftforge.net/net/minecraftforge/forge/26.4-67.0.5/forge-26.4-67.0.5-installer.jar"
        );
        assert_eq!(
            installer_url(LoaderKind::NeoForge, "26.4", "26.4.0.34-beta").expect("neoforge"),
            "https://maven.neoforged.net/releases/net/neoforged/neoforge/26.4.0.34-beta/neoforge-26.4.0.34-beta-installer.jar"
        );
        assert!(installer_url(LoaderKind::Fabric, "26.4", "0.17.2").is_err());
    }
}
