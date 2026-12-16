#![cfg(unix)]

use std::io::Write;
use std::sync::{Arc, Mutex};

use core_loaders::install::install_loader_profile_from_urls;
use core_loaders::{loader_version_id_for_profile, read_loader_marker};
use core_minecraft::install::{InstallProgress, InstallStage};
use core_minecraft::launch::read_version_json;
use core_profiles::model::{LoaderKind, Profile};
use eclat_core::{db::Database, paths::AppPaths, versions::VersionStore};
use sha1::{Digest, Sha1};
use tokio_util::sync::CancellationToken;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn sha1_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn native_jar() -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut buffer);
        writer
            .start_file("test.dll", zip::write::SimpleFileOptions::default())
            .expect("native entry");
        writer.write_all(b"native").expect("native bytes");
        writer.finish().expect("native zip");
    }
    buffer.into_inner()
}

fn profile() -> Profile {
    Profile {
        id: "profil-test".to_string(),
        name: "Profil test".to_string(),
        player_name: None,
        description: String::new(),
        mc_version: "test-version".to_string(),
        loader: LoaderKind::Fabric,
        loader_version: None,
        ram_mb: 4096,
        game_dir: "instances/profil-test".to_string(),
        icon: None,
        cover: None,
        created_at: "2026-12-01T00:00:00Z".to_string(),
        updated_at: "2026-12-01T00:00:00Z".to_string(),
        last_played_at: None,
    }
}

#[tokio::test]
async fn installs_fabric_and_prepares_a_launchable_version() {
    let server = MockServer::start().await;
    let client_jar = b"client-jar".to_vec();
    let library_jar = b"library-jar".to_vec();
    let loader_jar = b"fabric-loader-jar".to_vec();
    let native = native_jar();
    let log_config = b"<Configuration/>".to_vec();
    let asset = b"asset-bytes".to_vec();
    let asset_hash = sha1_hex(&asset);
    let asset_prefix = &asset_hash[..2];

    let asset_index = serde_json::json!({
        "objects": {
            "asset.txt": { "hash": asset_hash, "size": asset.len() }
        }
    });
    let asset_index_bytes = serde_json::to_vec(&asset_index).expect("asset index");

    let version_json = serde_json::json!({
        "id": "test-version",
        "type": "release",
        "mainClass": "net.minecraft.client.main.Main",
        "assets": "test",
        "assetIndex": {
            "id": "test",
            "sha1": sha1_hex(&asset_index_bytes),
            "size": asset_index_bytes.len(),
            "totalSize": asset.len(),
            "url": format!("{}/assets.json", server.uri())
        },
        "downloads": {
            "client": {
                "sha1": sha1_hex(&client_jar),
                "size": client_jar.len(),
                "url": format!("{}/client.jar", server.uri())
            }
        },
        "javaVersion": { "component": "test-runtime", "majorVersion": 25 },
        "libraries": [
            {
                "name": "org.example:library:1.0",
                "downloads": {
                    "artifact": {
                        "path": "org/example/library/1.0/library-1.0.jar",
                        "sha1": sha1_hex(&library_jar),
                        "size": library_jar.len(),
                        "url": format!("{}/library.jar", server.uri())
                    }
                }
            },
            {
                "name": "org.example:native:1.0:natives-test",
                "downloads": {
                    "artifact": {
                        "path": "org/example/native/1.0/native-1.0-natives-test.jar",
                        "sha1": sha1_hex(&native),
                        "size": native.len(),
                        "url": format!("{}/native.jar", server.uri())
                    }
                }
            }
        ],
        "arguments": {
            "game": ["--username", "${auth_player_name}"],
            "jvm": ["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"]
        },
        "logging": {
            "client": {
                "argument": "-Dlog4j.configurationFile=${path}",
                "file": {
                    "id": "client-test.xml",
                    "sha1": sha1_hex(&log_config),
                    "size": log_config.len(),
                    "url": format!("{}/log.xml", server.uri())
                },
                "type": "log4j2-xml"
            }
        }
    });
    let version_bytes = serde_json::to_vec(&version_json).expect("version json");

    let manifest = serde_json::json!({
        "latest": { "release": "test-version", "snapshot": "test-version" },
        "versions": [{
            "id": "test-version",
            "type": "release",
            "url": format!("{}/version.json", server.uri()),
            "sha1": sha1_hex(&version_bytes),
            "complianceLevel": 1,
            "time": "2026-12-01T00:00:00+00:00",
            "releaseTime": "2026-12-01T00:00:00+00:00"
        }]
    });

    let fabric_versions = serde_json::json!([
        { "loader": { "version": "0.18.0", "stable": false } },
        { "loader": { "version": "0.17.2", "stable": true } }
    ]);
    let fabric_profile = serde_json::json!({
        "id": "fabric-loader-0.17.2-test-version",
        "inheritsFrom": "test-version",
        "type": "release",
        "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
        "arguments": {
            "game": [],
            "jvm": ["-DFabricMcEmu= net.minecraft.client.main.Main"]
        },
        "libraries": [{
            "name": "net.fabricmc:fabric-loader:0.17.2",
            "url": format!("{}/maven", server.uri()),
            "sha1": sha1_hex(&loader_jar),
            "size": loader_jar.len()
        }]
    });

    Mock::given(method("GET"))
        .and(path("/manifest.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(manifest))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/version.json"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(version_bytes))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/assets.json"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(asset_index_bytes))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/client.jar"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(client_jar.clone()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/library.jar"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(library_jar))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/native.jar"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(native))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/log.xml"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(log_config))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/{asset_prefix}/{asset_hash}")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(asset))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/versions/loader/test-version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fabric_versions))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/versions/loader/test-version/0.17.2/profile/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fabric_profile))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/maven/net/fabricmc/fabric-loader/0.17.2/fabric-loader-0.17.2.jar",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(loader_jar.clone()))
        .mount(&server)
        .await;

    let directory = tempfile::tempdir().expect("temp dir");
    let paths = AppPaths::with_root(directory.path());
    let db = Database::open(directory.path().join("eclat.db")).expect("db");

    let java_path = directory.path().join("java");
    std::fs::write(
        &java_path,
        b"#!/bin/sh\necho 'openjdk version \"25.0.1\" 2025-10-21' >&2\n",
    )
    .expect("fake java");
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&java_path, std::fs::Permissions::from_mode(0o755))
            .expect("chmod");
    }

    let stages = Arc::new(Mutex::new(Vec::new()));
    let stages_for_callback = Arc::clone(&stages);
    let install = install_loader_profile_from_urls(
        &paths,
        &db,
        &profile(),
        Some(java_path.to_str().expect("java path")),
        4,
        &format!("{}/manifest.json", server.uri()),
        &server.uri(),
        Some(&server.uri()),
        CancellationToken::new(),
        Arc::new(move |progress: InstallProgress| {
            stages_for_callback
                .lock()
                .expect("stages")
                .push(progress.stage);
        }),
    )
    .await
    .expect("install fabric");

    assert_eq!(install.version_id, "fabric-loader-0.17.2-test-version");
    assert_eq!(install.loader_version, "0.17.2");

    let version_dir = paths.version_dir(&install.version_id).expect("version dir");
    assert!(version_dir
        .join("fabric-loader-0.17.2-test-version.json")
        .is_file());
    assert_eq!(
        std::fs::read(version_dir.join("fabric-loader-0.17.2-test-version.jar")).expect("jar"),
        client_jar
    );
    assert!(version_dir.join("natives/test.dll").is_file());
    assert!(paths
        .libraries_dir()
        .join("net/fabricmc/fabric-loader/0.17.2/fabric-loader-0.17.2.jar")
        .is_file());

    let merged = read_version_json(&paths, &install.version_id).expect("merged json");
    assert_eq!(
        merged.main_class,
        "net.fabricmc.loader.impl.launch.knot.KnotClient"
    );
    assert_eq!(merged.libraries.len(), 3);
    assert!(VersionStore::new(&db)
        .get(&install.version_id)
        .expect("stored")
        .is_some());

    let marker = read_loader_marker(&paths, "profil-test")
        .expect("marker read")
        .expect("marker");
    assert_eq!(marker.version_id, install.version_id);
    assert_eq!(marker.loader_version, "0.17.2");

    let mut installed_profile = profile();
    installed_profile.loader_version = None;
    assert_eq!(
        loader_version_id_for_profile(&paths, &installed_profile).expect("launchable"),
        install.version_id
    );

    let stages = stages.lock().expect("stages");
    for expected in [InstallStage::Downloading, InstallStage::Done] {
        assert!(stages.contains(&expected), "missing stage {expected:?}");
    }
}

#[tokio::test]
async fn reads_quilt_versions_from_the_official_shape() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/versions/loader/26.4"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            { "loader": { "version": "0.27.0", "build": 1 } },
            { "loader": { "version": "0.26.4", "build": 2 } }
        ])))
        .mount(&server)
        .await;

    let client = core_minecraft::http_client().expect("client");
    let versions = core_loaders::fetch_loader_versions(
        &client,
        LoaderKind::Quilt,
        "26.4",
        Some(&server.uri()),
    )
    .await
    .expect("quilt versions");

    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].version, "0.27.0");
    assert_eq!(versions[0].stable, None);
}

#[tokio::test]
async fn reports_a_missing_loader_for_the_version() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/versions/loader/26.4"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let client = core_minecraft::http_client().expect("client");
    let error = core_loaders::fetch_loader_versions(
        &client,
        LoaderKind::Fabric,
        "26.4",
        Some(&server.uri()),
    )
    .await
    .expect_err("missing");
    assert!(error.to_string().contains("pas de réponse"));
}
