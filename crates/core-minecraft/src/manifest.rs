use std::collections::HashMap;

use eclat_core::error::EclatError;
use serde::{Deserialize, Serialize};

use crate::version::{AssetIndex, VersionJson};
use crate::{fetch_bytes, verify_sha1};

pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
pub const ASSET_BASE_URL: &str = "https://resources.download.minecraft.net";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionSummary {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub compliance_level: Option<u32>,
    pub time: String,
    pub release_time: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AssetIndexFile {
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

pub async fn fetch_manifest(client: &reqwest::Client) -> Result<VersionManifest, EclatError> {
    fetch_manifest_from(client, VERSION_MANIFEST_URL).await
}

pub async fn fetch_manifest_from(
    client: &reqwest::Client,
    url: &str,
) -> Result<VersionManifest, EclatError> {
    let bytes = fetch_bytes(client, url).await?;
    serde_json::from_slice(&bytes)
        .map_err(|error| EclatError::Internal(format!("Manifeste Mojang illisible : {error}")))
}

pub fn find_version<'a>(
    manifest: &'a VersionManifest,
    version_id: &str,
) -> Result<&'a VersionSummary, EclatError> {
    manifest
        .versions
        .iter()
        .find(|version| version.id == version_id)
        .ok_or_else(|| {
            EclatError::NotFound(format!("La version Minecraft {version_id} n'existe pas."))
        })
}

pub async fn fetch_version_json(
    client: &reqwest::Client,
    summary: &VersionSummary,
) -> Result<VersionJson, EclatError> {
    let bytes = fetch_bytes(client, &summary.url).await?;
    let Some(expected) = summary.sha1.as_deref() else {
        return Err(EclatError::Validation(format!(
            "La version {} n'a pas d'empreinte SHA-1 dans le manifeste Mojang.",
            summary.id
        )));
    };
    verify_sha1(&bytes, expected)?;
    serde_json::from_slice(&bytes)
        .map_err(|_| EclatError::Internal("Version JSON illisible.".to_string()))
}

pub async fn fetch_asset_index(
    client: &reqwest::Client,
    index: &AssetIndex,
) -> Result<AssetIndexFile, EclatError> {
    let bytes = fetch_bytes(client, &index.url).await?;
    verify_sha1(&bytes, &index.sha1)?;
    if bytes.len() as u64 != index.size {
        return Err(EclatError::Validation(
            "L'index des assets n'a pas la taille annoncée.".to_string(),
        ));
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| EclatError::Internal("Index des assets illisible.".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_real_manifest_shape() {
        let raw = r#"{
            "latest": {"release": "26.4", "snapshot": "26.4"},
            "versions": [{
                "id": "26.4",
                "type": "release",
                "url": "https://example.invalid/26.4.json",
                "sha1": "abc",
                "complianceLevel": 1,
                "time": "2026-12-01T00:00:00+00:00",
                "releaseTime": "2026-12-01T00:00:00+00:00"
            }]
        }"#;
        let manifest: VersionManifest = serde_json::from_str(raw).expect("parse");
        assert_eq!(manifest.latest.release, "26.4");
        assert_eq!(
            find_version(&manifest, "26.4").expect("find").version_type,
            "release"
        );
        assert!(find_version(&manifest, "1.0").is_err());
    }
}
