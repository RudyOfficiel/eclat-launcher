use crate::version::{Artifact, Library};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MavenCoordinate {
    pub group: String,
    pub artifact: String,
    pub version: String,
    pub classifier: Option<String>,
}

pub fn parse_maven_name(name: &str) -> Option<MavenCoordinate> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 || parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    Some(MavenCoordinate {
        group: parts[0].to_string(),
        artifact: parts[1].to_string(),
        version: parts[2].to_string(),
        classifier: parts.get(3).map(|value| value.to_string()),
    })
}

pub fn maven_path(coordinate: &MavenCoordinate) -> String {
    let classifier = coordinate
        .classifier
        .as_ref()
        .map(|value| format!("-{value}"))
        .unwrap_or_default();
    format!(
        "{}/{}/{}/{}-{}{}.jar",
        coordinate.group.replace('.', "/"),
        coordinate.artifact,
        coordinate.version,
        coordinate.artifact,
        coordinate.version,
        classifier
    )
}

pub fn is_native_classifier(classifier: Option<&str>) -> bool {
    classifier
        .map(|value| value.starts_with("natives-"))
        .unwrap_or(false)
}

impl Library {
    pub fn is_native(&self) -> bool {
        if !self.natives.is_empty() {
            return true;
        }
        parse_maven_name(&self.name)
            .map(|coordinate| is_native_classifier(coordinate.classifier.as_deref()))
            .unwrap_or(false)
    }

    pub fn resolved_artifact(&self) -> Option<Artifact> {
        if let Some(downloads) = &self.downloads {
            if let Some(artifact) = &downloads.artifact {
                return Some(artifact.clone());
            }
        }
        let coordinate = parse_maven_name(&self.name)?;
        let path = maven_path(&coordinate);
        Some(Artifact {
            path: Some(path.clone()),
            sha1: None,
            size: None,
            url: format!("https://libraries.minecraft.net/{path}"),
        })
    }

    pub fn resolved_native_artifact(&self, os_key: &str) -> Option<(Artifact, String)> {
        let downloads = self.downloads.as_ref()?;
        if let Some(classifier) = self.natives.get(os_key) {
            if let Some(artifact) = downloads.classifiers.get(classifier) {
                return Some((artifact.clone(), classifier.clone()));
            }
        }
        let coordinate = parse_maven_name(&self.name)?;
        if is_native_classifier(coordinate.classifier.as_deref()) {
            return downloads
                .artifact
                .clone()
                .map(|artifact| (artifact, coordinate.classifier.clone().unwrap_or_default()));
        }
        None
    }

    pub fn artifact_path(&self) -> Option<String> {
        let artifact = self.resolved_artifact()?;
        if let Some(path) = artifact.path {
            return Some(path);
        }
        parse_maven_name(&self.name).map(|coordinate| maven_path(&coordinate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_maven_coordinates() {
        let coordinate = parse_maven_name("org.lwjgl:lwjgl:3.4.3:natives-windows").expect("parse");
        assert_eq!(coordinate.group, "org.lwjgl");
        assert_eq!(coordinate.artifact, "lwjgl");
        assert_eq!(coordinate.version, "3.4.3");
        assert_eq!(coordinate.classifier.as_deref(), Some("natives-windows"));
        assert_eq!(
            maven_path(&coordinate),
            "org/lwjgl/lwjgl/3.4.3/lwjgl-3.4.3-natives-windows.jar"
        );
    }

    #[test]
    fn detects_native_libraries() {
        assert!(is_native_classifier(Some("natives-windows")));
        assert!(!is_native_classifier(Some("sources")));
        assert!(!is_native_classifier(None));
    }
}
