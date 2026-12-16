use std::collections::HashMap;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use downloader::{DownloadProgress, DownloadTask, Downloader};
use eclat_core::{error::EclatError, paths::AppPaths};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

pub const JAVA_RUNTIME_MANIFEST_URL: &str =
    "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JavaSource {
    Managed,
    System,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaInstallation {
    pub path: PathBuf,
    pub version: String,
    pub major: u32,
    pub source: JavaSource,
}

#[derive(Debug, Deserialize)]
struct RuntimeEntry {
    manifest: RuntimeManifestRef,
    version: RuntimeVersion,
}

#[derive(Debug, Deserialize)]
struct RuntimeManifestRef {
    url: String,
}

#[derive(Debug, Deserialize)]
struct RuntimeVersion {
    name: String,
}

#[derive(Debug, Deserialize)]
struct RuntimeFiles {
    files: HashMap<String, RuntimeFile>,
}

#[derive(Debug, Deserialize)]
struct RuntimeFile {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    executable: bool,
    #[serde(default)]
    target: Option<String>,
    #[serde(default)]
    downloads: Option<RuntimeDownloads>,
}

#[derive(Debug, Deserialize)]
struct RuntimeDownloads {
    raw: RuntimeArtifact,
}

#[derive(Debug, Deserialize)]
struct RuntimeArtifact {
    sha1: String,
    size: u64,
    url: String,
}

pub fn platform_key() -> Result<&'static str, EclatError> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    match (os, arch) {
        ("windows", "x86_64") => Ok("windows-x64"),
        ("windows", "aarch64") => Ok("windows-arm64"),
        ("windows", "x86") => Ok("windows-x86"),
        ("macos", "aarch64") => Ok("mac-os-arm64"),
        ("macos", "x86_64") => Ok("mac-os"),
        ("linux", "x86_64") => Ok("linux"),
        ("linux", "aarch64") => Ok("linux-arm64"),
        ("linux", "x86") => Ok("linux-i386"),
        _ => Err(EclatError::Validation(format!(
            "Plateforme non prise en charge pour Java : {os}/{arch}."
        ))),
    }
}

pub fn java_executable_name() -> &'static str {
    if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }
}

pub fn normalize_java_path(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join("bin").join(java_executable_name())
    } else {
        path.to_path_buf()
    }
}

pub fn parse_java_version(output: &str) -> Option<(String, u32)> {
    let marker = "version \"";
    let start = output.find(marker)? + marker.len();
    let rest = &output[start..];
    let end = rest.find('"')?;
    let version = rest[..end].trim().to_string();
    if version.is_empty() {
        return None;
    }
    let major = if let Some(rest) = version.strip_prefix("1.") {
        rest.split(|character: char| !character.is_ascii_digit())
            .next()?
            .parse::<u32>()
            .ok()?
    } else {
        version
            .split(|character: char| !character.is_ascii_digit())
            .next()?
            .parse::<u32>()
            .ok()?
    };
    Some((version, major))
}

const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const PROBE_OUTPUT_LIMIT: u64 = 64 * 1024;

fn read_pipe_limited<R: Read + Send + 'static>(mut reader: R) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = reader.by_ref().take(PROBE_OUTPUT_LIMIT).read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });
    receiver
}

pub fn probe_java(path: &Path) -> Option<JavaInstallation> {
    let executable = normalize_java_path(path);
    if !executable.is_file() {
        return None;
    }
    // Un Java personnalisé doit vraiment s'appeler java.exe sous Windows :
    // cela empêche d'exécuter un programme arbitraire via ce réglage.
    #[cfg(windows)]
    {
        let valid_name = executable
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.eq_ignore_ascii_case("java.exe") || name.eq_ignore_ascii_case("javaw.exe")
            });
        if !valid_name {
            return None;
        }
    }
    let mut command = Command::new(&executable);
    command
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Évite l'ouverture d'une fenêtre de console pendant la détection de Java.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().ok()?;
    let stdout = read_pipe_limited(child.stdout.take()?);
    let stderr = read_pipe_limited(child.stderr.take()?);
    let start = Instant::now();
    let finished = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if start.elapsed() >= PROBE_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let stdout = stdout.recv_timeout(Duration::from_millis(300)).unwrap_or_default();
    let stderr = stderr.recv_timeout(Duration::from_millis(300)).unwrap_or_default();
    finished?;
    let mut text = String::from_utf8_lossy(&stdout).to_string();
    text.push('\n');
    text.push_str(&String::from_utf8_lossy(&stderr));
    let (version, major) = parse_java_version(&text)?;
    Some(JavaInstallation {
        path: executable,
        version,
        major,
        source: JavaSource::System,
    })
}

pub fn detect_java() -> Vec<JavaInstallation> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(home) = std::env::var("JAVA_HOME") {
        if !home.trim().is_empty() {
            candidates.push(PathBuf::from(home));
        }
    }

    if let Ok(path) = std::env::var("PATH") {
        let separator = if cfg!(windows) { ';' } else { ':' };
        for entry in path
            .split(separator)
            .filter(|entry| !entry.trim().is_empty())
        {
            candidates.push(PathBuf::from(entry).join(java_executable_name()));
        }
    }

    #[cfg(windows)]
    {
        let roots = [
            std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string()),
            std::env::var("ProgramFiles(x86)")
                .unwrap_or_else(|_| "C:\\Program Files (x86)".to_string()),
            std::env::var("LOCALAPPDATA").unwrap_or_default(),
        ];
        let vendors = [
            "Java",
            "Eclipse Adoptium",
            "Eclipse Foundation",
            "Microsoft",
            "Amazon Corretto",
            "Zulu",
            "BellSoft",
            "Semeru",
            "Programs\\Eclipse Adoptium",
        ];
        for root in roots.iter().filter(|root| !root.is_empty()) {
            for vendor in vendors {
                let directory = PathBuf::from(root).join(vendor);
                if let Ok(entries) = std::fs::read_dir(&directory) {
                    for entry in entries.flatten() {
                        candidates.push(entry.path().join("bin").join("java.exe"));
                    }
                }
            }
        }
    }

    #[cfg(unix)]
    {
        candidates.push(PathBuf::from("/usr/bin/java"));
        candidates.push(PathBuf::from("/usr/local/bin/java"));
        for root in ["/usr/lib/jvm", "/Library/Java/JavaVirtualMachines"] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for entry in entries.flatten() {
                    let base = entry.path();
                    candidates.push(base.join("bin").join("java"));
                    candidates.push(base.join("Contents/Home/bin/java"));
                }
            }
        }
    }

    let mut seen = std::collections::HashSet::new();
    let mut installations = Vec::new();
    for candidate in candidates {
        let normalized = normalize_java_path(&candidate);
        let key = std::fs::canonicalize(&normalized).unwrap_or_else(|_| normalized.clone());
        if !seen.insert(key) {
            continue;
        }
        if let Some(installation) = probe_java(&normalized) {
            installations.push(installation);
        }
    }
    installations.sort_by(|left, right| right.major.cmp(&left.major));
    installations
}

pub fn managed_runtime_dir(paths: &AppPaths, component: &str) -> Result<PathBuf, EclatError> {
    eclat_core::paths::validate_file_component(component)?;
    Ok(paths.java_dir().join(component))
}

pub fn managed_java_path(paths: &AppPaths, component: &str) -> Result<PathBuf, EclatError> {
    Ok(managed_runtime_dir(paths, component)?
        .join("bin")
        .join(java_executable_name()))
}

pub fn is_managed_runtime_complete(paths: &AppPaths, component: &str) -> bool {
    let Ok(directory) = managed_runtime_dir(paths, component) else {
        return false;
    };
    directory.join(".complete").is_file()
        && directory.join("bin").join(java_executable_name()).is_file()
}

pub async fn resolve_java(
    paths: &AppPaths,
    custom_path: Option<&str>,
    component: &str,
    required_major: u32,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(DownloadProgress) + Send + Sync>,
) -> Result<JavaInstallation, EclatError> {
    if let Some(custom) = custom_path.filter(|value| !value.trim().is_empty()) {
        let mut installation = probe_java(Path::new(custom.trim())).ok_or_else(|| {
            EclatError::Validation(
                "Le Java choisi dans les réglages est introuvable ou invalide.".to_string(),
            )
        })?;
        if installation.major != required_major {
            return Err(EclatError::Validation(format!(
                "Ce Java {} ne correspond pas à Java {} demandé par cette version.",
                installation.major, required_major
            )));
        }
        installation.source = JavaSource::Custom;
        return Ok(installation);
    }

    if is_managed_runtime_complete(paths, component) {
        if let Some(mut installation) = probe_java(&managed_java_path(paths, component)?) {
            if installation.major == required_major {
                installation.source = JavaSource::Managed;
                return Ok(installation);
            }
        }
        let _ =
            tokio::fs::remove_file(managed_runtime_dir(paths, component)?.join(".complete")).await;
    }

    if let Some(mut installation) = detect_java()
        .into_iter()
        .find(|installation| installation.major == required_major)
    {
        installation.source = JavaSource::System;
        return Ok(installation);
    }

    install_runtime(paths, component, required_major, cancel, on_progress).await
}

pub async fn install_runtime(
    paths: &AppPaths,
    component: &str,
    required_major: u32,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(DownloadProgress) + Send + Sync>,
) -> Result<JavaInstallation, EclatError> {
    install_runtime_from_manifest(
        paths,
        component,
        required_major,
        JAVA_RUNTIME_MANIFEST_URL,
        cancel,
        on_progress,
    )
    .await
}

pub async fn install_runtime_from_manifest(
    paths: &AppPaths,
    component: &str,
    required_major: u32,
    manifest_url: &str,
    cancel: CancellationToken,
    on_progress: Arc<dyn Fn(DownloadProgress) + Send + Sync>,
) -> Result<JavaInstallation, EclatError> {
    let platform = platform_key()?;
    downloader::validate_download_url(manifest_url)?;
    let client = reqwest::Client::builder()
        .user_agent(downloader::USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 8 {
                attempt.error("trop de redirections")
            } else if downloader::validate_download_url(attempt.url().as_str()).is_err() {
                attempt.error("redirection non sécurisée")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|error| EclatError::Internal(format!("Client HTTP invalide : {error}")))?;

    let response = client
        .get(manifest_url)
        .send()
        .await
        .map_err(|_| EclatError::Internal("Réseau Java : impossible de joindre le serveur.".to_string()))?;
    if !response.status().is_success() {
        return Err(EclatError::Internal(format!(
            "Le catalogue Java a répondu {}.",
            response.status().as_u16()
        )));
    }
    let catalog: HashMap<String, HashMap<String, Vec<RuntimeEntry>>> =
        read_json_limited(response, 8 * 1024 * 1024).await?;

    let entry = catalog
        .get(platform)
        .and_then(|components| components.get(component))
        .and_then(|entries| entries.first())
        .ok_or_else(|| {
            EclatError::NotFound(format!(
                "Mojang ne propose pas le runtime {component} pour {platform}."
            ))
        })?;

    downloader::validate_download_url(&entry.manifest.url)?;
    let response = client
        .get(&entry.manifest.url)
        .send()
        .await
        .map_err(|_| EclatError::Internal("Réseau Java : impossible de joindre le serveur.".to_string()))?;
    if !response.status().is_success() {
        return Err(EclatError::Internal(format!(
            "Le manifeste Java a répondu {}.",
            response.status().as_u16()
        )));
    }
    let runtime: RuntimeFiles = read_json_limited(response, 8 * 1024 * 1024).await?;

    let directory = managed_runtime_dir(paths, component)?;
    tokio::fs::create_dir_all(&directory).await?;

    let mut tasks = Vec::new();
    let mut executables = Vec::new();
    let mut links = Vec::new();

    for (relative, file) in &runtime.files {
        let destination = safe_join(&directory, relative)?;
        match file.kind.as_str() {
            "directory" => {
                tokio::fs::create_dir_all(&destination).await?;
            }
            "file" => {
                if let Some(downloads) = &file.downloads {
                    downloader::validate_download_url(&downloads.raw.url)?;
                    if downloads.raw.sha1.len() != 40
                        || !downloads.raw
                            .sha1
                            .chars()
                            .all(|character| character.is_ascii_hexdigit())
                    {
                        return Err(EclatError::Validation(
                            "Le manifeste Java contient une empreinte SHA-1 invalide.".to_string(),
                        ));
                    }
                    tasks.push(DownloadTask {
                        url: downloads.raw.url.clone(),
                        destination: destination.clone(),
                        sha1: Some(downloads.raw.sha1.clone()),
                        size: Some(downloads.raw.size),
                        label: format!("Java · {relative}"),
                    });
                    if file.executable {
                        executables.push(destination);
                    }
                }
            }
            "link" => {
                if let Some(target) = &file.target {
                    // La cible doit rester dans le dossier du runtime.
                    let _ = safe_join(&directory, target)?;
                    links.push((destination, target.clone()));
                }
            }
            _ => {}
        }
    }

    let downloader = Downloader::new(6)?;
    downloader
        .download_all(tasks, cancel.clone(), on_progress)
        .await?;

    for executable in executables {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let permissions = std::fs::Permissions::from_mode(0o755);
            tokio::fs::set_permissions(&executable, permissions).await?;
        }
        #[cfg(not(unix))]
        {
            let _ = executable;
        }
    }

    for (destination, target) in links {
        if destination.exists() {
            continue;
        }
        #[cfg(unix)]
        {
            let _ = tokio::fs::symlink(target, destination).await;
        }
        #[cfg(not(unix))]
        {
            let _ = (destination, target);
        }
    }

    let executable = managed_java_path(paths, component)?;
    let installation = probe_java(&executable).ok_or_else(|| {
        EclatError::Internal("Le runtime Java a été téléchargé mais ne démarre pas.".to_string())
    })?;
    if installation.major != required_major {
        return Err(EclatError::Validation(format!(
            "Le runtime Java installé est en version {}, pas {}.",
            installation.major, required_major
        )));
    }

    let marker = serde_json::json!({
        "component": component,
        "version": entry.version.name,
        "major": installation.major,
        "installedAt": chrono::Utc::now().to_rfc3339(),
    });
    tokio::fs::write(
        directory.join(".complete"),
        serde_json::to_vec_pretty(&marker)?,
    )
    .await?;

    Ok(JavaInstallation {
        path: executable,
        version: installation.version,
        major: installation.major,
        source: JavaSource::Managed,
    })
}

async fn read_json_limited<T: for<'de> Deserialize<'de>>(
    mut response: reqwest::Response,
    max: u64,
) -> Result<T, EclatError> {
    if response.content_length().is_some_and(|length| length > max) {
        return Err(EclatError::Validation(
            "La réponse du serveur Java est trop volumineuse.".to_string(),
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| EclatError::Internal("Réponse Java interrompue.".to_string()))?
    {
        if bytes.len() as u64 + chunk.len() as u64 > max {
            return Err(EclatError::Validation(
                "La réponse du serveur Java est trop volumineuse.".to_string(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| EclatError::Internal("Réponse Java illisible.".to_string()))
}

fn safe_join(root: &Path, relative: &str) -> Result<PathBuf, EclatError> {
    let candidate = Path::new(relative);
    if relative.is_empty() || candidate.is_absolute() {
        return Err(EclatError::Validation(format!(
            "Chemin Java invalide : {relative}"
        )));
    }
    for component in candidate.components() {
        let Component::Normal(value) = component else {
            return Err(EclatError::Validation(format!(
                "Chemin Java invalide : {relative}"
            )));
        };
        let Some(text) = value.to_str() else {
            return Err(EclatError::Validation(format!(
                "Chemin Java invalide : {relative}"
            )));
        };
        eclat_core::paths::validate_file_component(text)?;
    }
    Ok(root.join(candidate))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha1::{Digest, Sha1};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn sha1_hex(bytes: &[u8]) -> String {
        let mut hasher = Sha1::new();
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    }

    #[test]
    fn parses_modern_and_legacy_java_versions() {
        assert_eq!(
            parse_java_version("openjdk version \"25.0.1\" 2025-10-21"),
            Some(("25.0.1".to_string(), 25))
        );
        assert_eq!(
            parse_java_version("java version \"1.8.0_402\""),
            Some(("1.8.0_402".to_string(), 8))
        );
        assert_eq!(parse_java_version("no version here"), None);
    }

    #[test]
    fn rejects_unsafe_runtime_paths() {
        let root = Path::new("/tmp/java");
        assert!(safe_join(root, "bin/java").is_ok());
        assert!(safe_join(root, "../escape").is_err());
        assert!(safe_join(root, "/absolute").is_err());
        assert!(safe_join(root, "C:foo").is_err());
        assert!(safe_join(root, "bin/evil:stream").is_err());
        assert!(safe_join(root, "").is_err());
    }

    #[test]
    fn detects_java_without_panicking() {
        let installations = detect_java();
        for installation in installations {
            assert!(installation.major > 0);
            assert!(installation.path.is_file());
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn installs_a_runtime_from_a_manifest() {
        let server = MockServer::start().await;
        let platform = platform_key().expect("platform");

        let java_script = b"#!/bin/sh\necho 'openjdk version \"25.0.1\" 2025-10-21' >&2\n".to_vec();
        let modules = b"fake-modules".to_vec();

        let runtime_manifest = serde_json::json!({
            "files": {
                "bin": { "type": "directory" },
                "bin/java": {
                    "type": "file",
                    "executable": true,
                    "downloads": {
                        "raw": {
                            "sha1": sha1_hex(&java_script),
                            "size": java_script.len(),
                            "url": format!("{}/java", server.uri())
                        }
                    }
                },
                "lib": { "type": "directory" },
                "lib/modules": {
                    "type": "file",
                    "downloads": {
                        "raw": {
                            "sha1": sha1_hex(&modules),
                            "size": modules.len(),
                            "url": format!("{}/modules", server.uri())
                        }
                    }
                }
            }
        });

        Mock::given(method("GET"))
            .and(path("/java"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(java_script))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/modules"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(modules))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/runtime.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(runtime_manifest))
            .mount(&server)
            .await;

        let catalog = serde_json::json!({
            platform: {
                "test-runtime": [{
                    "manifest": { "url": format!("{}/runtime.json", server.uri()) },
                    "version": { "name": "25.0.1-test" }
                }]
            }
        });
        Mock::given(method("GET"))
            .and(path("/all.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(catalog))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        let installation = install_runtime_from_manifest(
            &paths,
            "test-runtime",
            25,
            &format!("{}/all.json", server.uri()),
            CancellationToken::new(),
            Arc::new(|_progress: DownloadProgress| {}),
        )
        .await
        .expect("install runtime");

        assert_eq!(installation.major, 25);
        assert_eq!(installation.source, JavaSource::Managed);
        assert!(paths
            .java_dir()
            .join("test-runtime")
            .join(".complete")
            .is_file());
        assert!(paths
            .java_dir()
            .join("test-runtime")
            .join("lib/modules")
            .is_file());
    }

    #[cfg(windows)]
    #[test]
    fn refuses_a_custom_java_that_is_not_java_exe() {
        let directory = tempfile::tempdir().expect("temp dir");
        let fake = directory.path().join("outil.exe");
        std::fs::write(&fake, b"not java").expect("fake");
        assert!(probe_java(&fake).is_none());
    }
}
