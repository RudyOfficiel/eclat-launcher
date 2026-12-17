//! Vérification manuelle contre les vrais serveurs (Mojang, Forge, NeoForge).
//!
//! Ce test n'est pas exécuté par `cargo test` : il télécharge plusieurs
//! centaines de mégaoctets et exécute l'installateur officiel Java.
//! Lancer avec :
//! `ECLAT_TEST_JAVA=/chemin/vers/java cargo test -p core-loaders --test real_installers -- --ignored --nocapture`

use std::sync::Arc;

use core_java::{resolve_java, JavaInstallation};
use core_loaders::{install_loader_profile, loader_version_id_for_profile, LoaderInstall};
use core_minecraft::launch::{build_launch_plan, read_version_json, LaunchProfile, LaunchSettings};
use core_profiles::model::{LoaderKind, Profile};
use eclat_core::{db::Database, paths::AppPaths};
use tokio_util::sync::CancellationToken;

fn profile(id: &str, loader: LoaderKind) -> Profile {
    Profile {
        id: id.to_string(),
        name: format!("Test {id}"),
        player_name: None,
        description: String::new(),
        mc_version: "26.4".to_string(),
        loader,
        loader_version: None,
        ram_mb: 4096,
        game_dir: format!("instances/{id}"),
        icon: None,
        cover: None,
        created_at: "2026-12-15T00:00:00Z".to_string(),
        updated_at: "2026-12-15T00:00:00Z".to_string(),
        last_played_at: None,
    }
}

async fn install_and_check(
    paths: &AppPaths,
    db: &Database,
    custom_java: &str,
    loader: LoaderKind,
) -> (Profile, LoaderInstall, JavaInstallation) {
    let mut profile = profile(
        if loader == LoaderKind::Forge {
            "forge-test"
        } else {
            "neoforge-test"
        },
        loader,
    );
    let cancel = CancellationToken::new();
    let progress = Arc::new(|progress: core_minecraft::install::InstallProgress| {
        println!("[{}] {}", progress.stage.as_str(), progress.message);
    });
    let install =
        install_loader_profile(paths, db, &profile, Some(custom_java), 8, cancel, progress)
            .await
            .expect("installation du loader");
    println!(
        "{} {} -> {}",
        loader.as_str(),
        install.loader_version,
        install.version_id
    );

    profile.loader_version = Some(install.loader_version.clone());
    assert_eq!(
        loader_version_id_for_profile(paths, &profile).expect("version installée"),
        install.version_id
    );

    let version = read_version_json(paths, &install.version_id).expect("version json");
    let expected_main = match loader {
        LoaderKind::Forge => "net.minecraftforge.bootstrap.ForgeBootstrap",
        LoaderKind::NeoForge => "net.neoforged.fml.startup.Client",
        other => panic!("loader inattendu : {other:?}"),
    };
    assert_eq!(version.main_class, expected_main);

    // Le moteur de lancement doit accepter la version fusionnée et toutes les
    // bibliothèques doivent exister sur le disque.
    let java = resolve_java(
        paths,
        Some(custom_java),
        "java-runtime-test",
        25,
        CancellationToken::new(),
        Arc::new(|_| {}),
    )
    .await
    .expect("java");
    let plan = build_launch_plan(
        paths,
        &version,
        &LaunchProfile {
            id: profile.id.clone(),
            name: profile.name.clone(),
            player_name: profile.player_name.clone(),
            mc_version: profile.mc_version.clone(),
            ram_mb: 4096,
        },
        &LaunchSettings {
            local_username: "Joueur".to_string(),
            jvm_args: String::new(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: false,
            local_skin: None,
        },
        &java,
    )
    .expect("plan de lancement");
    assert!(plan.args.iter().any(|arg| arg == expected_main));
    assert!(!plan.args.iter().any(|arg| arg.contains("${")));
    let classpath_index = plan
        .args
        .iter()
        .position(|arg| arg == "-cp")
        .expect("classpath");
    let classpath = &plan.args[classpath_index + 1];
    for entry in classpath.split(':') {
        assert!(
            std::path::Path::new(entry).is_file(),
            "entrée de classpath absente : {entry}"
        );
    }
    let native_dir = paths.natives_dir(&install.version_id).expect("natives");
    assert!(native_dir.is_dir());

    (profile, install, java)
}

#[tokio::test]
#[ignore = "réseau réel : télécharge Minecraft et exécute les installateurs Forge/NeoForge"]
async fn installs_real_forge_and_neoforge_for_26_4() {
    let custom_java =
        std::env::var("ECLAT_TEST_JAVA").expect("définis ECLAT_TEST_JAVA vers un binaire Java 25");
    let directory = tempfile::tempdir().expect("temp dir");
    let paths = AppPaths::with_root(directory.path());
    paths.ensure().expect("paths");
    let db = Database::open(paths.db_file()).expect("db");

    let (_forge_profile, forge, _) =
        install_and_check(&paths, &db, &custom_java, LoaderKind::Forge).await;
    assert_eq!(forge.loader, LoaderKind::Forge);
    assert!(forge.loader_version.starts_with("67."));

    let (_neo_profile, neoforge, _) =
        install_and_check(&paths, &db, &custom_java, LoaderKind::NeoForge).await;
    assert_eq!(neoforge.loader, LoaderKind::NeoForge);
    assert!(neoforge.loader_version.starts_with("26.4."));

    // La version 26.4 de base et les deux versions fusionnées coexistent.
    let forge_json = paths
        .version_dir(&forge.version_id)
        .expect("dir")
        .join(format!("{}.json", forge.version_id));
    let neoforge_json = paths
        .version_dir(&neoforge.version_id)
        .expect("dir")
        .join(format!("{}.json", neoforge.version_id));
    assert!(forge_json.is_file());
    assert!(neoforge_json.is_file());
    assert!(paths
        .version_dir("26.4")
        .expect("dir")
        .join("26.4.jar")
        .is_file());
}
