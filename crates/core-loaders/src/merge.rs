use core_minecraft::maven::{maven_path, parse_maven_name};
use core_minecraft::version::{
    Argument, Arguments, Artifact, Library, LibraryDownloads, VersionJson,
};
use eclat_core::{
    error::EclatError,
    paths::{validate_file_component, validate_relative_path},
};

/// Bibliothèque telle que publiée par Fabric ou Quilt : l'URL Maven est à la
/// racine de l'entrée, sans objet `downloads`.
#[derive(Debug, Clone, serde::Deserialize)]
struct LoaderLibrary {
    name: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    sha1: Option<String>,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    downloads: Option<LibraryDownloads>,
    #[serde(default)]
    rules: Vec<core_minecraft::version::Rule>,
    #[serde(default)]
    natives: std::collections::HashMap<String, String>,
    #[serde(default)]
    extract: Option<core_minecraft::version::Extract>,
}

#[derive(Debug)]
pub struct MergedProfile {
    pub version: VersionJson,
    pub added_libraries: Vec<Library>,
}

fn artifact_for(library: &LoaderLibrary) -> Result<Option<Artifact>, EclatError> {
    if let Some(artifact) = library
        .downloads
        .as_ref()
        .and_then(|downloads| downloads.artifact.as_ref())
    {
        return Ok(Some(artifact.clone()));
    }
    let Some(base) = library.url.as_ref() else {
        if library
            .downloads
            .as_ref()
            .is_some_and(|downloads| !downloads.classifiers.is_empty())
        {
            return Ok(None);
        }
        return Err(EclatError::Internal(format!(
            "La bibliothèque {} n'indique ni URL ni objet de téléchargement.",
            library.name
        )));
    };
    let coordinate = parse_maven_name(&library.name).ok_or_else(|| {
        EclatError::Validation(format!(
            "Coordonnées Maven invalides dans le profil du loader : {}",
            library.name
        ))
    })?;
    let relative = maven_path(&coordinate);
    validate_relative_path(&relative)?;
    Ok(Some(Artifact {
        url: format!("{}/{}", base.trim_end_matches('/'), relative),
        path: Some(relative),
        sha1: library.sha1.clone(),
        size: library.size,
    }))
}

fn normalize_library(library: &LoaderLibrary) -> Result<Library, EclatError> {
    let artifact = artifact_for(library)?;
    let classifiers = library
        .downloads
        .as_ref()
        .map(|downloads| downloads.classifiers.clone())
        .unwrap_or_default();
    let downloads = if artifact.is_some() || !classifiers.is_empty() {
        Some(LibraryDownloads {
            artifact,
            classifiers,
        })
    } else {
        None
    };
    Ok(Library {
        name: library.name.clone(),
        downloads,
        rules: library.rules.clone(),
        natives: library.natives.clone(),
        extract: library.extract.clone(),
    })
}

fn merge_arguments(base: Option<Arguments>, extra: Option<Arguments>) -> Option<Arguments> {
    match (base, extra) {
        (None, extra) => extra,
        (Some(base), None) => Some(base),
        (Some(base), Some(extra)) => Some(Arguments {
            game: merge_list(base.game, extra.game),
            jvm: merge_list(base.jvm, extra.jvm),
        }),
    }
}

/// Fusionne deux listes sans perdre l'ordre, en ignorant les doublons exacts
/// des arguments simples. Les arguments conditionnels sont toujours conservés.
fn merge_list(base: Vec<Argument>, extra: Vec<Argument>) -> Vec<Argument> {
    let mut merged = base;
    for argument in extra {
        if let Argument::Plain(value) = &argument {
            let duplicate = merged
                .iter()
                .any(|item| matches!(item, Argument::Plain(existing) if existing == value));
            if duplicate {
                continue;
            }
        }
        merged.push(argument);
    }
    merged
}

fn parse_arguments(value: Option<&serde_json::Value>) -> Result<Option<Arguments>, EclatError> {
    let Some(value) = value else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    serde_json::from_value::<Arguments>(value.clone())
        .map(Some)
        .map_err(|error| EclatError::Internal(format!("Arguments du loader illisibles : {error}")))
}

/// Construit le JSON de version exécutable par le moteur existant : identifiant
/// du loader, classe principale du loader, bibliothèques de base puis du loader,
/// arguments des deux, et métadonnées Mojang conservées.
pub fn build_merged_version(
    base: &VersionJson,
    loader_profile: &serde_json::Value,
    loader_id: &str,
) -> Result<MergedProfile, EclatError> {
    validate_file_component(loader_id)?;

    if let Some(inherits) = loader_profile
        .get("inheritsFrom")
        .and_then(|value| value.as_str())
    {
        if inherits.trim() != base.id.trim() {
            return Err(EclatError::Validation(format!(
                "Le profil du loader vise Minecraft {inherits}, pas {}.",
                base.id
            )));
        }
    }

    let main_class = loader_profile
        .get("mainClass")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            EclatError::Validation(
                "Le profil du loader ne déclare pas de classe principale.".to_string(),
            )
        })?;

    let libraries_value = loader_profile
        .get("libraries")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let mut added_libraries = Vec::new();
    for value in libraries_value {
        let library: LoaderLibrary = serde_json::from_value(value).map_err(|error| {
            EclatError::Internal(format!("Bibliothèque du loader illisible : {error}"))
        })?;
        added_libraries.push(normalize_library(&library)?);
    }

    if base.arguments.is_none() {
        return Err(EclatError::Validation(
            "Cette version de Minecraft utilise un ancien format de lancement. Les loaders demandent une version moderne."
                .to_string(),
        ));
    }

    let loader_arguments = parse_arguments(loader_profile.get("arguments"))?;
    let mut merged = base.clone();
    merged.id = loader_id.to_string();
    merged.main_class = main_class.to_string();
    merged.arguments = merge_arguments(base.arguments.clone(), loader_arguments);

    // Les doublons portent sur le nom Maven : deux entrées identiques dans le
    // classpath feraient échouer certains chargeurs.
    for library in &added_libraries {
        if merged
            .libraries
            .iter()
            .any(|existing| existing.name == library.name)
        {
            continue;
        }
        merged.libraries.push(library.clone());
    }

    Ok(MergedProfile {
        version: merged,
        added_libraries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_minecraft::version::ArgumentValue;

    fn base_version() -> VersionJson {
        serde_json::from_value(serde_json::json!({
            "id": "26.4",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "assets": "36",
            "assetIndex": {
                "id": "36",
                "sha1": "abc",
                "size": 1,
                "url": "https://example.invalid/assets.json"
            },
            "libraries": [{
                "name": "com.mojang:brigadier:1.0.18",
                "downloads": { "artifact": {
                    "path": "com/mojang/brigadier/1.0.18/brigadier-1.0.18.jar",
                    "sha1": "aaa",
                    "size": 1,
                    "url": "https://example.invalid/brigadier.jar"
                }}
            }],
            "arguments": {
                "game": ["--username", "--version"],
                "jvm": ["-cp", "${classpath}"]
            }
        }))
        .expect("base version")
    }

    #[test]
    fn merges_main_class_libraries_and_arguments() {
        let loader_profile = serde_json::json!({
            "id": "fabric-loader-0.17.2-26.4",
            "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
            "arguments": {
                "game": [],
                "jvm": ["-DFabricMcEmu= net.minecraft.client.main.Main"]
            },
            "libraries": [{
                "name": "net.fabricmc:fabric-loader:0.17.2",
                "url": "https://maven.fabricmc.net/",
                "sha1": "bbb",
                "size": 12
            }]
        });

        let merged = build_merged_version(
            &base_version(),
            &loader_profile,
            "fabric-loader-0.17.2-26.4",
        )
        .expect("merge");

        assert_eq!(merged.version.id, "fabric-loader-0.17.2-26.4");
        assert_eq!(
            merged.version.main_class,
            "net.fabricmc.loader.impl.launch.knot.KnotClient"
        );
        assert_eq!(merged.version.libraries.len(), 2);
        assert_eq!(merged.added_libraries.len(), 1);
        assert_eq!(merged.version.assets, "36");
        assert!(merged.version.asset_index.is_some());

        let arguments = merged.version.arguments.expect("arguments");
        assert_eq!(arguments.game.len(), 2);
        assert_eq!(arguments.jvm.len(), 3);
        assert!(arguments.jvm.iter().any(
            |argument| matches!(argument, Argument::Plain(value) if value.contains("FabricMcEmu"))
        ));

        let added = &merged.version.libraries[1];
        let artifact = added
            .downloads
            .as_ref()
            .and_then(|downloads| downloads.artifact.as_ref())
            .expect("artifact");
        assert_eq!(
            artifact.url,
            "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.17.2/fabric-loader-0.17.2.jar"
        );
        assert_eq!(
            artifact.path.as_deref(),
            Some("net/fabricmc/fabric-loader/0.17.2/fabric-loader-0.17.2.jar")
        );
    }

    #[test]
    fn keeps_conditional_arguments_intact() {
        let loader_profile = serde_json::json!({
            "mainClass": "example.Main",
            "arguments": {
                "game": [],
                "jvm": ["-Dfabric.side=client"]
            },
            "libraries": []
        });
        let mut base = base_version();
        base.arguments = Some(Arguments {
            game: vec![Argument::Conditional {
                rules: Vec::new(),
                value: ArgumentValue::One("--demo".to_string()),
            }],
            jvm: vec![Argument::Plain("-cp".to_string())],
        });
        let merged = build_merged_version(&base, &loader_profile, "quilt-loader-0.27.0-26.4")
            .expect("merge");
        let arguments = merged.version.arguments.expect("arguments");
        assert_eq!(arguments.game.len(), 1);
        assert_eq!(arguments.jvm.len(), 2);
    }

    #[test]
    fn rejects_a_profile_without_main_class() {
        let error =
            build_merged_version(&base_version(), &serde_json::json!({}), "x-loader-1-26.4")
                .expect_err("main class");
        assert!(error.to_string().contains("classe principale"));
    }

    #[test]
    fn rejects_a_library_without_url() {
        let loader_profile = serde_json::json!({
            "mainClass": "example.Main",
            "arguments": { "game": [], "jvm": [] },
            "libraries": [{ "name": "net.example:lib:1.0" }]
        });
        let error = build_merged_version(&base_version(), &loader_profile, "fabric-loader-1-26.4")
            .expect_err("url");
        assert!(error.to_string().contains("net.example:lib:1.0"));
    }

    #[test]
    fn refuses_legacy_versions_without_modern_arguments() {
        let mut base = base_version();
        base.arguments = None;
        base.minecraft_arguments = Some("--username ${auth_player_name}".to_string());
        let loader_profile = serde_json::json!({
            "mainClass": "example.Main",
            "libraries": []
        });
        let error = build_merged_version(&base, &loader_profile, "fabric-loader-1-26.4")
            .expect_err("legacy");
        assert!(error.to_string().contains("ancien format"));
    }
}
