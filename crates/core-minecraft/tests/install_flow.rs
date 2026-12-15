#![cfg(unix)]

use std::io::Write;
use std::sync::{Arc, Mutex};

use core_minecraft::install::{install_vanilla_from_urls, InstallProgress, InstallStage};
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

#[tokio::test]
async fn installs_a_complete_version_from_mojang_shaped_metadata() {
    let server = MockServer::start().await;
    let client_jar = b"client-jar".to_vec();
    let library_jar = b"library-jar".to_vec();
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
        "mainClass": "test.Main",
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
        .respond_with(ResponseTemplate::new(200).set_body_bytes(client_jar))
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
    let report = install_vanilla_from_urls(
        &paths,
        &db,
        "test-version",
        Some(java_path.to_str().expect("java path")),
        4,
        &format!("{}/manifest.json", server.uri()),
        &server.uri(),
        CancellationToken::new(),
        Arc::new(move |progress: InstallProgress| {
            stages_for_callback
                .lock()
                .expect("stages")
                .push(progress.stage);
        }),
    )
    .await
    .expect("install");

    assert_eq!(report.version.id, "test-version");
    assert_eq!(
        report.version.java_component.as_deref(),
        Some("test-runtime")
    );
    assert_eq!(report.version.java_major, Some(25));
    assert_eq!(report.java.major, 25);
    assert!(report.files >= 5);

    let version_dir = paths.version_dir("test-version").expect("version dir");
    assert!(version_dir.join("test-version.json").is_file());
    assert!(version_dir.join("test-version.jar").is_file());
    assert!(version_dir.join("natives/test.dll").is_file());
    assert!(paths
        .libraries_dir()
        .join("org/example/library/1.0/library-1.0.jar")
        .is_file());
    assert!(paths
        .assets_dir()
        .join("objects")
        .join(asset_prefix)
        .join(&asset_hash)
        .is_file());
    assert!(paths.log_configs_dir().join("client-test.xml").is_file());
    let index_path = paths.assets_dir().join("indexes/test.json");
    assert!(index_path.is_file());
    let index: serde_json::Value =
        serde_json::from_slice(&std::fs::read(index_path).expect("asset index"))
            .expect("asset index json");
    assert!(index["objects"]["asset.txt"].is_object());
    assert!(VersionStore::new(&db)
        .get("test-version")
        .expect("stored")
        .is_some());

    let stages = stages.lock().expect("stages");
    for expected in [
        InstallStage::Downloading,
        InstallStage::Extracting,
        InstallStage::Java,
        InstallStage::Done,
    ] {
        assert!(stages.contains(&expected), "missing stage {expected:?}");
    }
}
