use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use core_backup::{create_backup, delete_backup, list_backups, restore_backup, BackupKind};
use core_profiles::model::{LoaderKind, Profile};
use eclat_core::paths::AppPaths;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

fn profile() -> Profile {
    Profile {
        id: "profil-test".to_string(),
        name: "Survie test".to_string(),
        player_name: None,
        description: String::new(),
        mc_version: "26.4".to_string(),
        loader: LoaderKind::Vanilla,
        loader_version: None,
        ram_mb: 4096,
        game_dir: "instances/profil-test".to_string(),
        icon: None,
        cover: None,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        last_played_at: None,
    }
}

fn seeded_instance(root: &Path) -> AppPaths {
    let paths = AppPaths::with_root(root);
    paths.ensure().expect("folders");
    let instance = paths.instance_dir("profil-test").expect("instance");
    std::fs::create_dir_all(instance.join("saves/Monde/region")).expect("world");
    std::fs::create_dir_all(instance.join("config")).expect("config");
    std::fs::write(instance.join("saves/Monde/level.dat"), b"niveau").expect("level");
    std::fs::write(instance.join("saves/Monde/region/r.0.0.mca"), b"region").expect("region");
    std::fs::write(instance.join("config/mod.toml"), b"reglage = 1").expect("config file");
    std::fs::write(instance.join("options.txt"), b"fov:0.5").expect("options");
    paths
}

#[test]
fn creates_a_readable_archive_with_a_manifest() {
    let temp = TempDir::new().expect("temp");
    let paths = seeded_instance(temp.path());

    let info = create_backup(&paths, &profile(), BackupKind::Manual).expect("backup");
    assert!(info.size_bytes > 0);
    assert!(info.file_name.ends_with("_manual.zip"));
    assert_eq!(info.profile_id, "profil-test");
    assert_eq!(info.kind, BackupKind::Manual);

    let file = File::open(&info.path).expect("zip");
    let mut archive = ZipArchive::new(file).expect("readable zip");
    let mut names = Vec::new();
    for index in 0..archive.len() {
        names.push(
            archive
                .by_index(index)
                .expect("entry")
                .name()
                .expect("name")
                .to_string(),
        );
    }
    assert!(names.iter().any(|name| name == "eclat-backup.json"));
    assert!(names.iter().any(|name| name == "saves/Monde/level.dat"));
    assert!(names.iter().any(|name| name == "options.txt"));
    assert!(names.iter().any(|name| name == "config/mod.toml"));

    let manifest = archive.by_name("eclat-backup.json").expect("manifest");
    let mut content = String::new();
    {
        let mut manifest = manifest;
        manifest.read_to_string(&mut content).expect("read");
    }
    assert!(content.contains("\"app\": \"eclat-launcher\""));
    assert!(content.contains("\"mcVersion\": \"26.4\""));

    let listed = list_backups(&paths).expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, info.id);
    assert_eq!(listed[0].size_bytes, info.size_bytes);
}

#[test]
fn restore_brings_back_the_saved_files_and_protects_current_data() {
    let temp = TempDir::new().expect("temp");
    let paths = seeded_instance(temp.path());
    let info = create_backup(&paths, &profile(), BackupKind::Manual).expect("backup");

    let instance = paths.instance_dir("profil-test").expect("instance");
    std::fs::write(instance.join("saves/Monde/level.dat"), b"abime").expect("damage");
    std::fs::write(instance.join("options.txt"), b"fov:0.9").expect("damage");

    let report = restore_backup(&paths, &profile(), &info.id).expect("restore");
    assert_eq!(report.restored_files, 4);
    assert!(report.safety_backup_id.is_some());
    assert_eq!(
        std::fs::read(instance.join("saves/Monde/level.dat")).expect("file"),
        b"niveau"
    );
    assert_eq!(
        std::fs::read(instance.join("options.txt")).expect("file"),
        b"fov:0.5"
    );

    // The safety backup keeps the damaged state, so a restore can be undone.
    let safety_id = report.safety_backup_id.expect("safety id");
    assert_ne!(safety_id, info.id);
    restore_backup(&paths, &profile(), &safety_id).expect("safety restore");
    assert_eq!(
        std::fs::read(instance.join("saves/Monde/level.dat")).expect("file"),
        b"abime"
    );
    assert_eq!(list_backups(&paths).expect("list").len(), 3);
}

#[test]
fn refuses_a_zip_without_the_eclat_manifest() {
    let temp = TempDir::new().expect("temp");
    let paths = seeded_instance(temp.path());
    let directory = paths.backups_dir().join("profil-test");
    std::fs::create_dir_all(&directory).expect("dir");
    let path = directory.join("etranger.zip");
    {
        let file = File::create(&path).expect("file");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        writer
            .start_file("saves/Monde/level.dat", options)
            .expect("entry");
        writer.write_all(b"autre").expect("write");
        writer.finish().expect("finish");
    }

    let error = restore_backup(&paths, &profile(), "etranger").expect_err("must refuse");
    assert!(error.to_string().contains("sauvegarde Éclat"));
    assert!(list_backups(&paths).expect("list").is_empty());
}

#[test]
fn refuses_an_archive_that_escapes_the_instance() {
    let temp = TempDir::new().expect("temp");
    let paths = seeded_instance(temp.path());
    let directory = paths.backups_dir().join("profil-test");
    std::fs::create_dir_all(&directory).expect("dir");
    let path = directory.join("piege.zip");

    let created = {
        let file = File::create(&path).expect("file");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        let mut manifest = serde_json::json!({
            "format": 1,
            "app": "eclat-launcher",
            "appVersion": "0.1.0",
            "profileId": "profil-test",
            "profileName": "Survie test",
            "mcVersion": "26.4",
            "loader": "vanilla",
            "createdAt": "2026-01-01T00:00:00Z",
            "kind": "manual"
        })
        .to_string();
        manifest.push('\n');
        writer
            .start_file("eclat-backup.json", options)
            .expect("manifest");
        writer.write_all(manifest.as_bytes()).expect("write");
        let started = writer.start_file("../evasion.txt", options);
        let created = if started.is_ok() {
            writer.write_all(b"evasion").is_ok()
        } else {
            false
        };
        let _ = writer.finish();
        created
    };

    if created {
        let error = restore_backup(&paths, &profile(), "piege").expect_err("must refuse");
        assert!(error.to_string().contains("chemin interdit"));
        assert!(!temp.path().join("evasion.txt").exists());
    } else {
        // The zip writer already refuses traversal names.
        assert!(std::fs::read_dir(temp.path()).expect("root").all(|entry| {
            entry
                .map(|item| item.file_name() != "evasion.txt")
                .unwrap_or(true)
        }));
    }
}

#[test]
fn deletes_one_backup_and_keeps_the_others() {
    let temp = TempDir::new().expect("temp");
    let paths = seeded_instance(temp.path());
    let first = create_backup(&paths, &profile(), BackupKind::Manual).expect("first");
    let second = create_backup(&paths, &profile(), BackupKind::Automatic).expect("second");
    assert_ne!(first.file_name, second.file_name);

    delete_backup(&paths, &first.profile_id, &first.id).expect("delete");
    let listed = list_backups(&paths).expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, second.id);

    let error = delete_backup(&paths, &first.profile_id, &first.id).expect_err("gone");
    assert!(error.to_string().contains("n'existe pas"));
}

#[test]
fn refuses_to_back_up_an_empty_instance() {
    let temp = TempDir::new().expect("temp");
    let paths = AppPaths::with_root(temp.path());
    paths.ensure().expect("folders");
    std::fs::create_dir_all(paths.instance_dir("profil-test").expect("instance")).expect("dir");

    let error = create_backup(&paths, &profile(), BackupKind::Manual).expect_err("empty");
    assert!(error.to_string().contains("Aucun monde"));
}
