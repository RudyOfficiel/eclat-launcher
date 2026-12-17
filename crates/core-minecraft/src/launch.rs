use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use core_java::JavaInstallation;
use eclat_core::{error::EclatError, paths::AppPaths};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::install::artifact_path;
use crate::rules::{native_library_name_matches, rules_allow, RuleContext};
use crate::version::{Argument, VersionJson};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub player_name: Option<String>,
    pub mc_version: String,
    pub ram_mb: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSkin {
    pub agent_jar: PathBuf,
    pub skin_png: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchSettings {
    pub local_username: String,
    pub jvm_args: String,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub fullscreen: bool,
    #[serde(default)]
    pub local_skin: Option<LocalSkin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
}

pub fn offline_uuid(username: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{username}").as_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest);
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes).to_string()
}

fn natives_library_path(natives_dir: &Path) -> PathBuf {
    let flat = natives_dir.join("java");
    let has_binary = std::fs::read_dir(&flat)
        .map(|entries| entries.flatten().any(|entry| entry.path().is_file()))
        .unwrap_or(false);
    if has_binary {
        flat
    } else {
        natives_dir.to_path_buf()
    }
}

pub fn read_version_json(paths: &AppPaths, version_id: &str) -> Result<VersionJson, EclatError> {
    let path = paths
        .version_dir(version_id)?
        .join(format!("{version_id}.json"));
    let bytes = std::fs::read(&path).map_err(|_| {
        EclatError::NotFound(format!(
            "La version {version_id} n'est pas installée. Installe-la depuis l'onglet Versions."
        ))
    })?;
    serde_json::from_slice(&bytes)
        .map_err(|error| EclatError::Internal(format!("Version JSON illisible : {error}")))
}

pub fn build_launch_plan(
    paths: &AppPaths,
    version: &VersionJson,
    profile: &LaunchProfile,
    settings: &LaunchSettings,
    java: &JavaInstallation,
) -> Result<LaunchPlan, EclatError> {
    let username = profile
        .player_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| settings.local_username.trim())
        .to_string();
    validate_username(&username)?;
    if version.main_class.trim().is_empty() {
        return Err(EclatError::Validation(
            "Cette version ne déclare pas de classe principale.".to_string(),
        ));
    }

    let version_dir = paths.version_dir(&version.id)?;
    let client_jar = version_dir.join(format!("{}.jar", version.id));
    if !client_jar.is_file() {
        return Err(EclatError::NotFound(
            "Le fichier client de cette version est absent. Réinstalle la version.".to_string(),
        ));
    }
    let natives_dir = paths.natives_dir(&version.id)?;
    if !natives_dir.is_dir() {
        return Err(EclatError::NotFound(
            "Les bibliothèques natives sont absentes. Réinstalle la version.".to_string(),
        ));
    }
    let natives_library_path = natives_library_path(&natives_dir);
    let game_dir = paths.instance_dir(&profile.id)?;
    std::fs::create_dir_all(&game_dir)?;

    let context = RuleContext::current().with_feature(
        "has_custom_resolution",
        !settings.fullscreen && settings.resolution_width > 0 && settings.resolution_height > 0,
    );
    let mut classpath_entries = vec![client_jar.clone()];
    for library in &version.libraries {
        if !rules_allow(&library.rules, &context) {
            continue;
        }
        // Ne jamais placer dans le classpath un jar natif d'une autre
        // architecture (natives-windows-arm64 ou -x86 sur un PC x64).
        if !native_library_name_matches(&library.name, &context) {
            continue;
        }
        let Some(artifact) = library.resolved_artifact() else {
            continue;
        };
        let path = artifact_path(&artifact, library, None)?;
        let file = paths.libraries_dir().join(path);
        if !file.is_file() {
            return Err(EclatError::NotFound(format!(
                "La bibliothèque {} est absente. Réinstalle la version.",
                library.name
            )));
        }
        classpath_entries.push(file);
    }
    let mut seen = HashSet::new();
    classpath_entries.retain(|path| seen.insert(path.clone()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = classpath_entries
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(separator);

    let asset_index_name = version
        .asset_index
        .as_ref()
        .map(|index| index.id.clone())
        .unwrap_or_else(|| version.assets.clone());
    let username = username.as_str();
    let uuid = offline_uuid(username);
    let launcher_version = env!("CARGO_PKG_VERSION");

    let mut substitutions = HashMap::new();
    substitutions.insert(
        "natives_directory".to_string(),
        natives_dir.to_string_lossy().to_string(),
    );
    substitutions.insert("launcher_name".to_string(), "EclatLauncher".to_string());
    substitutions.insert("launcher_version".to_string(), launcher_version.to_string());
    substitutions.insert("classpath".to_string(), classpath.clone());
    substitutions.insert("classpath_separator".to_string(), separator.to_string());
    substitutions.insert(
        "library_directory".to_string(),
        paths.libraries_dir().to_string_lossy().to_string(),
    );
    substitutions.insert("version_name".to_string(), version.id.clone());
    substitutions.insert(
        "game_directory".to_string(),
        game_dir.to_string_lossy().to_string(),
    );
    substitutions.insert(
        "assets_root".to_string(),
        paths.assets_dir().to_string_lossy().to_string(),
    );
    substitutions.insert("assets_index_name".to_string(), asset_index_name);
    substitutions.insert("auth_player_name".to_string(), username.to_string());
    substitutions.insert("auth_uuid".to_string(), uuid.clone());
    substitutions.insert("auth_access_token".to_string(), "0".to_string());
    substitutions.insert("auth_session".to_string(), "-".to_string());
    substitutions.insert("clientid".to_string(), String::new());
    substitutions.insert("auth_xuid".to_string(), String::new());
    substitutions.insert("user_type".to_string(), "legacy".to_string());
    substitutions.insert("version_type".to_string(), version.version_type.clone());
    substitutions.insert(
        "resolution_width".to_string(),
        settings.resolution_width.to_string(),
    );
    substitutions.insert(
        "resolution_height".to_string(),
        settings.resolution_height.to_string(),
    );
    substitutions.insert(
        "game_assets".to_string(),
        paths.assets_dir().to_string_lossy().to_string(),
    );
    substitutions.insert("user_properties".to_string(), "{}".to_string());
    substitutions.insert("profile_name".to_string(), profile.name.clone());
    substitutions.insert(
        "primary_jar".to_string(),
        client_jar.to_string_lossy().to_string(),
    );
    substitutions.insert("quickPlayPath".to_string(), String::new());
    substitutions.insert("quickPlaySingleplayer".to_string(), String::new());
    substitutions.insert("quickPlayMultiplayer".to_string(), String::new());
    substitutions.insert("quickPlayRealms".to_string(), String::new());

    let mut jvm_args = vec![
        format!("-Xms{}M", (profile.ram_mb / 2).clamp(256, 512)),
        format!("-Xmx{}M", profile.ram_mb),
    ];

    if let Some(arguments) = &version.arguments {
        for argument in evaluate_arguments(&arguments.jvm, &context, &substitutions)? {
            if argument.starts_with("-Djava.library.path=") {
                jvm_args.push(format!(
                    "-Djava.library.path={}",
                    natives_library_path.to_string_lossy()
                ));
            } else {
                jvm_args.push(argument);
            }
        }
    } else {
        jvm_args.push(format!(
            "-Djava.library.path={}",
            natives_library_path.to_string_lossy()
        ));
        jvm_args.push("-cp".to_string());
        jvm_args.push(classpath.clone());
        jvm_args.push("-Dminecraft.launcher.brand=EclatLauncher".to_string());
        jvm_args.push(format!("-Dminecraft.launcher.version={launcher_version}"));
    }

    if let Some(logging) = &version.logging {
        if let Some(client_logging) = &logging.client {
            let path = paths.log_configs_dir().join(&client_logging.file.id);
            if path.is_file() {
                let argument = client_logging
                    .argument
                    .replace("${path}", &path.to_string_lossy());
                if !jvm_args.iter().any(|existing| existing == &argument) {
                    jvm_args.push(argument);
                }
            }
        }
    }

    for argument in split_command_line(&settings.jvm_args) {
        let lower = argument.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "-cp" | "-classpath" | "--class-path" | "-djava.library.path"
        ) || lower.starts_with("-djava.library.path=")
        {
            return Err(EclatError::Validation(
                "Les arguments JVM personnalisés ne peuvent pas redéfinir le classpath ou java.library.path. Retire -cp, -classpath ou -Djava.library.path de Paramètres."
                    .to_string(),
            ));
        }
        jvm_args.push(argument);
    }

    if let Some(skin) = &settings.local_skin {
        if !skin.agent_jar.is_file() {
            return Err(EclatError::NotFound(
                "Le fichier d'application des skins est absent. Réinstalle le launcher."
                    .to_string(),
            ));
        }
        if !skin.skin_png.is_file() {
            return Err(EclatError::NotFound(
                "Le skin sélectionné est introuvable.".to_string(),
            ));
        }
        let agent = skin.agent_jar.to_string_lossy();
        let png = skin.skin_png.to_string_lossy();
        if agent.contains('\n') || agent.contains('\r') || png.contains('\n') || png.contains('\r')
        {
            return Err(EclatError::Validation(
                "Le chemin du skin sélectionné est invalide.".to_string(),
            ));
        }
        jvm_args.push(format!("-javaagent:{agent}"));
        jvm_args.push(format!("-Dofflineskininjector.skin={png}"));
        jvm_args.push("-Dofflineskininjector.mode=self".to_string());
        jvm_args.push("-Dofflineskininjector.model=classic".to_string());
        jvm_args.push(format!("-Dofflineskininjector.uuid={uuid}"));
        jvm_args.push(format!("-Dofflineskininjector.name={username}"));
    }

    if !jvm_args
        .iter()
        .any(|argument| argument == "-cp" || argument == "-classpath")
    {
        jvm_args.push("-cp".to_string());
        jvm_args.push(classpath.clone());
    }
    if !jvm_args
        .iter()
        .any(|argument| argument.starts_with("-Djava.library.path="))
    {
        jvm_args.push(format!(
            "-Djava.library.path={}",
            natives_library_path.to_string_lossy()
        ));
    }

    let mut game_args = if let Some(arguments) = &version.arguments {
        evaluate_arguments(&arguments.game, &context, &substitutions)?
    } else if let Some(legacy) = &version.minecraft_arguments {
        let mut values = Vec::new();
        for token in split_command_line(legacy) {
            values.push(substitute(&token, &substitutions)?);
        }
        values
    } else {
        vec![
            "--username".to_string(),
            username.to_string(),
            "--session".to_string(),
            "-".to_string(),
            "--version".to_string(),
            version.id.clone(),
            "--gameDir".to_string(),
            game_dir.to_string_lossy().to_string(),
            "--assetsDir".to_string(),
            paths.assets_dir().to_string_lossy().to_string(),
            "--assetIndex".to_string(),
            version.assets.clone(),
            "--uuid".to_string(),
            offline_uuid(username),
            "--accessToken".to_string(),
            "0".to_string(),
            "--userType".to_string(),
            "legacy".to_string(),
            "--versionType".to_string(),
            version.version_type.clone(),
        ]
    };

    if settings.fullscreen && !game_args.iter().any(|argument| argument == "--fullscreen") {
        game_args.push("--fullscreen".to_string());
    }

    let mut args = jvm_args;
    args.push(version.main_class.clone());
    args.extend(game_args);

    Ok(LaunchPlan {
        program: java.path.clone(),
        args,
        cwd: game_dir,
        env: Vec::new(),
    })
}

pub fn spawn(plan: &LaunchPlan) -> Result<Child, EclatError> {
    let mut command = Command::new(&plan.program);
    command
        .args(&plan.args)
        .current_dir(&plan.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Sans ce drapeau, Windows ouvre une fenêtre de console vide (souvent
    // affichée comme un terminal PowerShell) pour java.exe, qui est un
    // programme console même quand Minecraft s'ouvre dans sa propre fenêtre.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    for (key, value) in &plan.env {
        command.env(key, value);
    }
    command.spawn().map_err(|error| {
        let lower = error.to_string().to_lowercase();
        let explanation = if error.kind() == std::io::ErrorKind::NotFound
            || lower.contains("os error 2")
            || lower.contains("cannot find the file")
        {
            "Java est introuvable. Vérifie le chemin de Java dans Paramètres, ou vide-le pour laisser Éclat télécharger Java."
        } else if error.kind() == std::io::ErrorKind::OutOfMemory
            || lower.contains("not enough memory")
            || lower.contains("out of memory")
        {
            "Pas assez de mémoire pour démarrer Java. Ferme d'autres applications, puis réessaie."
        } else if error.kind() == std::io::ErrorKind::PermissionDenied
            || lower.contains("access is denied")
            || lower.contains("os error 5")
        {
            "Windows a refusé de démarrer Java. Vérifie les droits ou l'antivirus, puis réessaie."
        } else {
            "Java n'a pas pu démarrer. Vérifie le chemin de Java dans Paramètres, puis réessaie."
        };
        EclatError::Internal(explanation.to_string())
    })
}

/// Reconnaît, dans la sortie de Minecraft, une ligne qui prouve que le jeu a
/// fini de démarrer et affiche son écran principal.
pub fn line_marks_game_started(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains("sound engine started")
        || lower.contains("reloading resourcemanager")
        || lower.contains("narrator library")
        || (lower.contains("created:") && lower.contains("minecraft:textures/atlas"))
}

/// Explique l'arrêt de Minecraft en français, sans afficher de code brut.
/// Le début du journal est consulté d'abord : il nomme souvent la cause
/// réelle (mémoire, mod incompatible, pilote graphique).
pub fn explain_exit(code: Option<i32>, log_tail: &str) -> String {
    let log = log_tail.to_lowercase();
    let has = |patterns: &[&str]| patterns.iter().any(|pattern| log.contains(pattern));

    if has(&[
        "outofmemoryerror",
        "java heap space",
        "could not reserve enough space",
        "insufficient memory",
        "unable to allocate",
    ]) {
        return "Pas assez de mémoire pour faire tourner Minecraft. Réduis la RAM allouée dans Profils ou ferme d'autres applications, puis réessaie.".to_string();
    }
    if has(&["unsupportedclassversionerror"]) {
        return "La version de Java installée est trop ancienne pour ce Minecraft. Laisse le champ Java vide dans Paramètres pour qu'Éclat télécharge la bonne version.".to_string();
    }
    if has(&[
        "incompatible mods found",
        "missing or unsupported mandatory dependencies",
        "modloadingexception",
        "mod loading has failed",
        "incompatible mod set",
        "some of your mods are incompatible",
    ]) {
        return "Un mod est incompatible avec cette version ou il manque une dépendance. Ouvre l'onglet Journaux pour voir le mod en cause, puis retire-le ou installe la dépendance manquante.".to_string();
    }
    if has(&[
        "classnotfoundexception",
        "noclassdeffounderror",
        "could not find or load main class",
    ]) {
        return "Un fichier de Minecraft est manquant ou abîmé. Réinstalle la version depuis l'onglet Versions, puis réessaie.".to_string();
    }
    if has(&[
        "glfw error",
        "failed to create window",
        "pixel format not accelerated",
        "wgl: the driver does not appear to support opengl",
        "your graphics driver does not appear to support opengl",
    ]) {
        return "La carte graphique n'a pas pu créer la fenêtre du jeu. Mets à jour tes pilotes graphiques, puis réessaie.".to_string();
    }
    if has(&[
        "unrecognized vm option",
        "could not create the java virtual machine",
    ]) {
        return "Une option Java du lancement est refusée par cette version de Java. Vérifie les arguments JVM dans Paramètres (ou vide-les), puis réessaie.".to_string();
    }
    if has(&[
        "exception_access_violation",
        "a fatal error has been detected by the java runtime environment",
    ]) {
        return "Java a planté pendant le démarrage, souvent à cause d'un mod ou d'un pilote graphique. Ouvre l'onglet Journaux pour voir la première erreur.".to_string();
    }

    let windows_access_violation =
        matches!(code, Some(value) if value == -1073741819 || value as u32 == 0xC0000005);
    let windows_stack_overflow =
        matches!(code, Some(value) if value == -1073741571 || value as u32 == 0xC00000FD);
    if windows_access_violation {
        return "Java a planté en accédant à la mémoire, souvent à cause d'un mod ou des pilotes graphiques. Ouvre l'onglet Journaux pour voir la première erreur.".to_string();
    }
    if windows_stack_overflow {
        return "Le jeu a manqué de mémoire. Réduis la RAM dans Profils ou retire des mods, puis réessaie.".to_string();
    }
    match code {
        Some(137) | Some(-9) => "Minecraft a été arrêté par le système, souvent par manque de mémoire. Ferme d'autres applications, puis réessaie.".to_string(),
        Some(143) | Some(-15) => "Minecraft a été arrêté de force.".to_string(),
        None => "Minecraft s'est arrêté brutalement, souvent à cause d'un manque de mémoire ou d'un mod. Ouvre l'onglet Journaux pour voir la cause.".to_string(),
        Some(_) => "Minecraft s'est arrêté à cause d'une erreur pendant le démarrage. Ouvre l'onglet Journaux pour voir la première erreur.".to_string(),
    }
}

fn validate_username(username: &str) -> Result<(), EclatError> {
    let username = username.trim();
    if !(3..=16).contains(&username.chars().count())
        || !username
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        return Err(EclatError::Validation(
            "Le pseudo en jeu doit contenir 3 à 16 lettres, chiffres ou tirets bas.".to_string(),
        ));
    }
    Ok(())
}

fn evaluate_arguments(
    arguments: &[Argument],
    context: &RuleContext,
    substitutions: &HashMap<String, String>,
) -> Result<Vec<String>, EclatError> {
    let mut values = Vec::new();
    for argument in arguments {
        match argument {
            Argument::Plain(value) => values.push(substitute(value, substitutions)?),
            Argument::Conditional { rules, value } => {
                if rules_allow(rules, context) {
                    for value in value.values() {
                        values.push(substitute(&value, substitutions)?);
                    }
                }
            }
        }
    }
    Ok(values)
}

/// Remplace les placeholders `${nom}` en une seule passe : une valeur insérée
/// (nom de profil, pseudo) n'est jamais réinterprétée comme un placeholder.
fn substitute(value: &str, substitutions: &HashMap<String, String>) -> Result<String, EclatError> {
    let mut result = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find("${") {
        result.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(EclatError::Validation(format!(
                "Placeholder inconnu dans les arguments : {}",
                &rest[start..]
            )));
        };
        let key = &after[..end];
        let Some(replacement) = substitutions.get(key) else {
            return Err(EclatError::Validation(format!(
                "Placeholder inconnu dans les arguments : ${{{key}}}"
            )));
        };
        result.push_str(replacement);
        rest = &after[end + 1..];
    }
    result.push_str(rest);
    Ok(result)
}

/// Découpe les arguments JVM personnalisés. Les antislashs restent littéraux
/// (chemins Windows), sauf devant un guillemet double pour l'échapper.
pub fn split_command_line(input: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\\' && chars.peek() == Some(&'"') && quote != Some('\'') {
            chars.next();
            current.push('"');
            continue;
        }
        if let Some(active) = quote {
            if character == active {
                quote = None;
            } else {
                current.push(character);
            }
        } else if character == '"' || character == '\'' {
            quote = Some(character);
        } else if character.is_whitespace() {
            if !current.is_empty() {
                arguments.push(std::mem::take(&mut current));
            }
        } else {
            current.push(character);
        }
    }
    if !current.is_empty() {
        arguments.push(current);
    }
    arguments
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::VersionJson;
    use eclat_core::paths::AppPaths;

    fn fixture() -> VersionJson {
        serde_json::from_str(include_str!("../tests/fixtures/26.4.json")).expect("fixture")
    }

    #[test]
    fn explains_launch_exit_without_raw_codes() {
        let memory = explain_exit(
            Some(1),
            "[main/ERROR]: java.lang.OutOfMemoryError: Java heap space\n",
        );
        assert!(memory.contains("Pas assez de mémoire"), "{memory}");

        let mods = explain_exit(
            Some(1),
            "Missing or unsupported mandatory dependencies:\nMod ID: sodium",
        );
        assert!(mods.contains("mod est incompatible"), "{mods}");

        let generic = explain_exit(Some(-2), "some unrelated game output");
        assert!(!generic.contains("-2"), "{generic}");
        assert!(generic.contains("Journaux"), "{generic}");

        let crash = explain_exit(Some(-1073741819), "");
        assert!(crash.contains("planté"), "{crash}");
        assert!(!crash.contains("1073741819"), "{crash}");

        let missing = explain_exit(
            Some(1),
            "java.lang.UnsupportedClassVersionError: net/minecraft",
        );
        assert!(missing.contains("Java"), "{missing}");

        let killed = explain_exit(None, "");
        assert!(killed.contains("brutalement"), "{killed}");
    }

    #[test]
    fn detects_when_minecraft_has_started() {
        assert!(line_marks_game_started(
            "[Render thread/INFO]: Sound engine started"
        ));
        assert!(line_marks_game_started(
            "[Render thread/INFO]: Reloading ResourceManager: vanilla"
        ));
        assert!(line_marks_game_started(
            "[Render thread/INFO]: Created: 1024x512x4 minecraft:textures/atlas/blocks.png-atlas"
        ));
        assert!(line_marks_game_started(
            "[Render thread/INFO]: Narrator library for x64 successfully loaded"
        ));
        assert!(!line_marks_game_started(
            "[Render thread/INFO]: Setting user: Joueur"
        ));
        assert!(!line_marks_game_started(
            "[main/ERROR]: java.lang.OutOfMemoryError: Java heap space"
        ));
    }

    #[test]
    fn offline_uuid_is_stable_and_version_three() {
        let first = offline_uuid("Joueur");
        let second = offline_uuid("Joueur");
        assert_eq!(first, second);
        assert_eq!(first.chars().nth(14), Some('3'));
        assert_ne!(first, offline_uuid("AutreJoueur"));
    }

    #[test]
    fn splits_quoted_jvm_arguments() {
        assert_eq!(
            split_command_line("-Xmx4G -Dfoo=\"bar baz\" '-Dqux=hello world'"),
            vec!["-Xmx4G", "-Dfoo=bar baz", "-Dqux=hello world"]
        );
        assert_eq!(
            split_command_line(r#"-Dfoo=C:\Users\test -Dbar="C:\Program Files\Java" -Dbaz=\"quoted\""#),
            vec![
                r"-Dfoo=C:\Users\test",
                r"-Dbar=C:\Program Files\Java",
                "-Dbaz=\"quoted\""
            ]
        );
    }

    #[test]
    fn rejects_unknown_placeholders_and_does_not_reinterpret_values() {
        let substitutions = HashMap::new();
        assert!(substitute("${unknown}", &substitutions).is_err());
        assert_eq!(substitute("hello", &substitutions).expect("plain"), "hello");

        let substitutions = HashMap::from([
            ("profile_name".to_string(), "${auth_player_name}".to_string()),
            ("auth_player_name".to_string(), "Joueur".to_string()),
        ]);
        assert_eq!(
            substitute("${profile_name}", &substitutions).expect("single pass"),
            "${auth_player_name}"
        );
    }

    #[test]
    fn refuses_user_overrides_of_classpath_and_native_path() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let version = fixture();
        let version_dir = paths.version_dir("26.4").expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        std::fs::write(version_dir.join("26.4.jar"), b"client").expect("client jar");
        let context = RuleContext::current();
        for library in &version.libraries {
            if !rules_allow(&library.rules, &context) {
                continue;
            }
            if let Some(artifact) = library.resolved_artifact() {
                let path = artifact_path(&artifact, library, None).expect("artifact path");
                let destination = paths.libraries_dir().join(path);
                std::fs::create_dir_all(destination.parent().expect("parent")).expect("dir");
                std::fs::write(destination, b"library").expect("library");
            }
        }
        std::fs::create_dir_all(paths.natives_dir("26.4").expect("natives")).expect("natives");
        let profile = LaunchProfile {
            id: "00000000-0000-4000-8000-000000000001".to_string(),
            name: "Test".to_string(),
            player_name: None,
            mc_version: "26.4".to_string(),
            ram_mb: 4096,
        };
        let settings = LaunchSettings {
            local_username: "Joueur".to_string(),
            jvm_args: "-cp evil.jar".to_string(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: false,
            local_skin: None,
        };
        let java = JavaInstallation {
            path: directory.path().join("java"),
            version: "25.0.1".to_string(),
            major: 25,
            source: core_java::JavaSource::Managed,
        };
        assert!(build_launch_plan(&paths, &version, &profile, &settings, &java).is_err());
    }

    #[test]
    fn builds_a_complete_plan_from_the_real_fixture() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let version = fixture();
        let version_dir = paths.version_dir("26.4").expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        std::fs::write(version_dir.join("26.4.jar"), b"client").expect("client jar");

        let context = RuleContext::current();
        for library in &version.libraries {
            if !rules_allow(&library.rules, &context) {
                continue;
            }
            if let Some(artifact) = library.resolved_artifact() {
                let path = artifact_path(&artifact, library, None).expect("artifact path");
                let destination = paths.libraries_dir().join(path);
                std::fs::create_dir_all(destination.parent().expect("parent")).expect("dir");
                std::fs::write(destination, b"library").expect("library");
            }
        }

        let natives = paths.natives_dir("26.4").expect("natives");
        std::fs::create_dir_all(natives.join("java")).expect("natives dir");
        std::fs::write(natives.join("java").join("lwjgl.dll"), b"native")
            .expect("native file");
        let log_configs = paths.log_configs_dir();
        std::fs::create_dir_all(&log_configs).expect("logs dir");
        std::fs::write(log_configs.join("client-1.21.2.xml"), b"<Configuration/>")
            .expect("log config");

        let java_path = directory.path().join("java");
        std::fs::write(&java_path, b"fake").expect("java");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&java_path, std::fs::Permissions::from_mode(0o755))
                .expect("chmod");
        }

        let profile = LaunchProfile {
            id: "00000000-0000-4000-8000-000000000001".to_string(),
            name: "Test".to_string(),
            player_name: None,
            mc_version: "26.4".to_string(),
            ram_mb: 4096,
        };
        let settings = LaunchSettings {
            local_username: "Joueur".to_string(),
            jvm_args: "-Dtest.eclat=1".to_string(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: true,
            local_skin: None,
        };
        let java = JavaInstallation {
            path: java_path.clone(),
            version: "25.0.1".to_string(),
            major: 25,
            source: core_java::JavaSource::Managed,
        };

        let plan =
            build_launch_plan(&paths, &version, &profile, &settings, &java).expect("launch plan");
        assert_eq!(plan.program, java_path);
        assert!(plan.args.contains(&"-Xmx4096M".to_string()));
        assert!(plan.args.contains(&"-Dtest.eclat=1".to_string()));
        assert!(plan
            .args
            .contains(&"net.minecraft.client.main.Main".to_string()));
        assert!(plan.args.contains(&"--username".to_string()));
        assert!(plan.args.contains(&"Joueur".to_string()));
        assert!(plan.args.contains(&"--version".to_string()));
        assert!(plan.args.contains(&"26.4".to_string()));
        assert!(plan.args.contains(&"--assetIndex".to_string()));
        assert!(plan.args.contains(&"36".to_string()));
        assert!(plan.args.contains(&"--fullscreen".to_string()));
        let expected_native_path = format!(
            "-Djava.library.path={}",
            natives.join("java").display()
        );
        assert!(plan.args.iter().any(|argument| {
            argument.replace('\\', "/") == expected_native_path.replace('\\', "/")
        }));
        assert!(!plan.args.contains(&"--width".to_string()));
        assert!(plan
            .args
            .iter()
            .any(|argument| argument.starts_with("-Dlog4j.configurationFile=")));
        assert!(!plan.args.iter().any(|argument| argument.contains("${")));

        let classpath_index = plan
            .args
            .iter()
            .position(|argument| argument == "-cp")
            .expect("classpath");
        let classpath = &plan.args[classpath_index + 1];
        assert!(classpath.contains("26.4.jar"));
        if cfg!(windows) {
            assert!(classpath.contains("natives-windows"));
        } else {
            assert!(!classpath.contains("natives-windows"));
        }
    }

    #[test]
    fn uses_the_profile_player_name_for_the_game_identity() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let version = fixture();
        let version_dir = paths.version_dir("26.4").expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        std::fs::write(version_dir.join("26.4.jar"), b"client").expect("client jar");

        let context = RuleContext::current();
        for library in &version.libraries {
            if !rules_allow(&library.rules, &context) {
                continue;
            }
            if let Some(artifact) = library.resolved_artifact() {
                let path = artifact_path(&artifact, library, None).expect("artifact path");
                let destination = paths.libraries_dir().join(path);
                std::fs::create_dir_all(destination.parent().expect("parent")).expect("dir");
                std::fs::write(destination, b"library").expect("library");
            }
        }
        let natives = paths.natives_dir("26.4").expect("natives");
        std::fs::create_dir_all(&natives).expect("natives dir");
        let log_configs = paths.log_configs_dir();
        std::fs::create_dir_all(&log_configs).expect("logs dir");
        std::fs::write(log_configs.join("client-1.21.2.xml"), b"<Configuration/>")
            .expect("log config");

        let java_path = directory.path().join("java");
        std::fs::write(&java_path, b"fake").expect("java");
        let java = JavaInstallation {
            path: java_path,
            version: "25.0.1".to_string(),
            major: 25,
            source: core_java::JavaSource::Managed,
        };
        let profile = LaunchProfile {
            id: "00000000-0000-4000-8000-000000000001".to_string(),
            name: "Survie".to_string(),
            player_name: Some("Rudy_26".to_string()),
            mc_version: "26.4".to_string(),
            ram_mb: 4096,
        };
        let settings = LaunchSettings {
            local_username: "Joueur".to_string(),
            jvm_args: String::new(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: false,
            local_skin: None,
        };

        let plan = build_launch_plan(&paths, &version, &profile, &settings, &java)
            .expect("launch plan");
        assert!(plan.args.contains(&"Rudy_26".to_string()));
        assert!(!plan.args.contains(&"Joueur".to_string()));
        assert!(plan.args.contains(&offline_uuid("Rudy_26")));
        assert!(plan.args.contains(&"--width".to_string()));
        assert!(plan.args.contains(&"1280".to_string()));
        assert!(plan.args.contains(&"--height".to_string()));
        assert!(plan.args.contains(&"720".to_string()));

        let mut without_name = profile;
        without_name.player_name = None;
        let fallback = build_launch_plan(&paths, &version, &without_name, &settings, &java)
            .expect("fallback plan");
        assert!(fallback.args.contains(&"Joueur".to_string()));
    }

    #[test]
    fn adds_local_skin_agent_arguments_before_the_main_class() {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let version = fixture();
        let main_class = version.main_class.clone();
        let version_dir = paths.version_dir("26.4").expect("version dir");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        std::fs::write(version_dir.join("26.4.jar"), b"client").expect("client jar");
        let context = RuleContext::current();
        for library in &version.libraries {
            if !rules_allow(&library.rules, &context) {
                continue;
            }
            if let Some(artifact) = library.resolved_artifact() {
                let path = artifact_path(&artifact, library, None).expect("artifact path");
                let destination = paths.libraries_dir().join(path);
                std::fs::create_dir_all(destination.parent().expect("parent")).expect("dir");
                std::fs::write(destination, b"library").expect("library");
            }
        }
        std::fs::create_dir_all(paths.natives_dir("26.4").expect("natives")).expect("natives");
        let java = JavaInstallation {
            path: directory.path().join("java"),
            version: "25.0.1".to_string(),
            major: 25,
            source: core_java::JavaSource::Managed,
        };
        let profile = LaunchProfile {
            id: "00000000-0000-4000-8000-000000000001".to_string(),
            name: "Test".to_string(),
            player_name: Some("Rudy_26".to_string()),
            mc_version: "26.4".to_string(),
            ram_mb: 4096,
        };
        let agent = directory.path().join("offlineskininjector.jar");
        let skin = directory.path().join("skin.png");
        std::fs::write(&agent, b"jar").expect("agent");
        std::fs::write(&skin, b"png").expect("skin");
        let settings = LaunchSettings {
            local_username: "Joueur".to_string(),
            jvm_args: "-Dcustom=1".to_string(),
            resolution_width: 1280,
            resolution_height: 720,
            fullscreen: false,
            local_skin: Some(LocalSkin {
                agent_jar: agent.clone(),
                skin_png: skin.clone(),
            }),
        };

        let plan = build_launch_plan(&paths, &version, &profile, &settings, &java).expect("plan");
        let main_index = plan
            .args
            .iter()
            .position(|argument| argument == &main_class)
            .expect("classe principale");
        let expected = [
            format!("-javaagent:{}", agent.display()),
            format!("-Dofflineskininjector.skin={}", skin.display()),
            "-Dofflineskininjector.mode=self".to_string(),
            "-Dofflineskininjector.model=classic".to_string(),
            format!("-Dofflineskininjector.uuid={}", offline_uuid("Rudy_26")),
            "-Dofflineskininjector.name=Rudy_26".to_string(),
        ];
        for wanted in expected {
            let index = plan
                .args
                .iter()
                .position(|argument| argument == &wanted)
                .unwrap_or_else(|| panic!("argument absent : {wanted}"));
            assert!(
                index < main_index,
                "{wanted} doit précéder la classe principale"
            );
        }
        assert!(plan.args.iter().any(|argument| argument == "-Dcustom=1"));

        let mut without_skin = settings.clone();
        without_skin.local_skin = None;
        let plain = build_launch_plan(&paths, &version, &profile, &without_skin, &java)
            .expect("plan sans skin");
        assert!(!plain.args.iter().any(|argument| {
            argument.starts_with("-javaagent:") || argument.starts_with("-Dofflineskininjector.")
        }));

        let mut missing_agent = settings.clone();
        missing_agent.local_skin = Some(LocalSkin {
            agent_jar: directory.path().join("absent.jar"),
            skin_png: skin,
        });
        assert!(build_launch_plan(&paths, &version, &profile, &missing_agent, &java).is_err());
    }
}
