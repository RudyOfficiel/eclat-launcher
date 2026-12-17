use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use eclat_core::error::EclatError;
use futures::stream::{self, StreamExt};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;

pub const USER_AGENT: &str =
    "EclatLauncher/0.9.2 (+https://github.com/RudyOfficiel/eclat-launcher)";

/// Plafond de sécurité pour un téléchargement dont la taille n'est pas annoncée.
pub const MAX_DOWNLOAD_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Refuse les URL qui ne sont pas en HTTPS, sauf les serveurs de test locaux.
pub fn validate_download_url(url: &str) -> Result<(), EclatError> {
    let parsed = reqwest::Url::parse(url).map_err(|_| {
        EclatError::Validation("L'adresse de téléchargement est invalide.".to_string())
    })?;
    if parsed.scheme() == "https" {
        return Ok(());
    }
    let host = parsed.host_str().unwrap_or_default();
    if parsed.scheme() == "http" && matches!(host, "127.0.0.1" | "localhost" | "[::1]") {
        return Ok(());
    }
    Err(EclatError::Validation(
        "L'adresse de téléchargement n'est pas sécurisée (HTTPS requis).".to_string(),
    ))
}

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub destination: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct DownloadProgress {
    pub completed_files: usize,
    pub total_files: usize,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    pub current_label: String,
}

#[derive(Clone)]
pub struct Downloader {
    client: reqwest::Client,
    concurrency: usize,
}

impl Downloader {
    pub fn new(concurrency: usize) -> Result<Self, EclatError> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(300))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 8 {
                    attempt.error("trop de redirections")
                } else if validate_download_url(attempt.url().as_str()).is_err() {
                    attempt.error("redirection non sécurisée")
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .map_err(|error| EclatError::Internal(format!("Client HTTP invalide : {error}")))?;
        Ok(Self {
            client,
            concurrency: concurrency.clamp(1, 16),
        })
    }

    pub async fn download_all(
        &self,
        tasks: Vec<DownloadTask>,
        cancel: CancellationToken,
        on_progress: Arc<dyn Fn(DownloadProgress) + Send + Sync>,
    ) -> Result<(), EclatError> {
        if tasks.is_empty() {
            return Ok(());
        }

        let total_files = tasks.len();
        let bytes_total: u64 = tasks.iter().filter_map(|task| task.size).sum();
        let state = Arc::new(ProgressState {
            completed_files: AtomicUsize::new(0),
            bytes_downloaded: AtomicU64::new(0),
            total_files,
            bytes_total,
            current_label: std::sync::Mutex::new(String::new()),
        });

        let cancel_siblings = cancel.clone();
        let results = stream::iter(tasks)
            .map(|task| {
                let client = self.client.clone();
                let cancel = cancel.clone();
                let state = Arc::clone(&state);
                let on_progress = Arc::clone(&on_progress);
                let cancel_siblings = cancel_siblings.clone();
                async move {
                    let result = download_one(&client, &task, &cancel, &state, &on_progress).await;
                    if let Err(error) = &result {
                        if !matches!(error, EclatError::Cancelled(_)) {
                            cancel_siblings.cancel();
                        }
                    }
                    if result.is_ok() {
                        state.completed_files.fetch_add(1, Ordering::Relaxed);
                        emit(&state, &on_progress);
                    }
                    result
                }
            })
            .buffer_unordered(self.concurrency)
            .collect::<Vec<Result<(), EclatError>>>()
            .await;

        let mut cancelled_error: Option<EclatError> = None;
        for result in results {
            if let Err(error) = result {
                if matches!(error, EclatError::Cancelled(_)) {
                    if cancelled_error.is_none() {
                        cancelled_error = Some(error);
                    }
                } else {
                    return Err(error);
                }
            }
        }
        if let Some(error) = cancelled_error {
            return Err(error);
        }
        Ok(())
    }
}

struct ProgressState {
    completed_files: AtomicUsize,
    bytes_downloaded: AtomicU64,
    total_files: usize,
    bytes_total: u64,
    current_label: std::sync::Mutex<String>,
}

fn emit(state: &ProgressState, on_progress: &Arc<dyn Fn(DownloadProgress) + Send + Sync>) {
    let current_label = state
        .current_label
        .lock()
        .map(|label| label.clone())
        .unwrap_or_default();
    on_progress(DownloadProgress {
        completed_files: state.completed_files.load(Ordering::Relaxed),
        total_files: state.total_files,
        bytes_downloaded: state.bytes_downloaded.load(Ordering::Relaxed),
        bytes_total: state.bytes_total,
        current_label,
    });
}

async fn download_one(
    client: &reqwest::Client,
    task: &DownloadTask,
    cancel: &CancellationToken,
    state: &Arc<ProgressState>,
    on_progress: &Arc<dyn Fn(DownloadProgress) + Send + Sync>,
) -> Result<(), EclatError> {
    validate_download_url(&task.url)?;
    if cancel.is_cancelled() {
        return Err(EclatError::Cancelled("Téléchargement annulé.".to_string()));
    }

    if task.destination.exists() {
        if let Some(expected) = &task.sha1 {
            if verify_file(&task.destination, expected).await? {
                // Fichier déjà présent et valide : compte sa taille dans la
                // progression pour ne pas laisser la barre bloquée à 0 %.
                let existing = tokio::fs::metadata(&task.destination)
                    .await
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
                state.bytes_downloaded.fetch_add(existing, Ordering::Relaxed);
                return Ok(());
            }
            tokio::fs::remove_file(&task.destination).await?;
        } else {
            let existing = tokio::fs::metadata(&task.destination)
                .await
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            state.bytes_downloaded.fetch_add(existing, Ordering::Relaxed);
            return Ok(());
        }
    }

    if let Some(parent) = task.destination.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    if let Ok(mut label) = state.current_label.lock() {
        *label = task.label.clone();
    }

    let part = part_path(&task.destination);
    if let Some(expected) = task.size {
        if let Ok(metadata) = tokio::fs::metadata(&part).await {
            if metadata.len() > expected {
                let _ = tokio::fs::remove_file(&part).await;
            }
        }
    }
    let mut last_error: Option<EclatError> = None;

    for attempt in 0..3u32 {
        if cancel.is_cancelled() {
            return Err(EclatError::Cancelled("Téléchargement annulé.".to_string()));
        }

        match download_attempt(client, task, &part, cancel, state, on_progress).await {
            Ok(()) => {
                if let Some(expected) = &task.sha1 {
                    if !verify_file(&part, expected).await? {
                        // Contenu corrompu (réponse abîmée ou fichier .part
                        // périmé) : on supprime et on retente au lieu d'échouer
                        // définitivement au premier essai.
                        let _ = tokio::fs::remove_file(&part).await;
                        last_error = Some(EclatError::Validation(format!(
                            "Le fichier téléchargé est corrompu : {}",
                            task.label
                        )));
                        if attempt < 2 {
                            tokio::time::sleep(Duration::from_millis(500 * (attempt as u64 + 1)))
                                .await;
                        }
                        continue;
                    }
                }
                tokio::fs::rename(&part, &task.destination).await?;
                return Ok(());
            }
            Err(EclatError::Cancelled(message)) => {
                return Err(EclatError::Cancelled(message));
            }
            Err(error) => {
                last_error = Some(error);
                if attempt < 2 {
                    tokio::time::sleep(Duration::from_millis(500 * (attempt as u64 + 1))).await;
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| {
        EclatError::Internal(format!("Le téléchargement a échoué : {}", task.label))
    }))
}

async fn download_attempt(
    client: &reqwest::Client,
    task: &DownloadTask,
    part: &Path,
    cancel: &CancellationToken,
    state: &Arc<ProgressState>,
    on_progress: &Arc<dyn Fn(DownloadProgress) + Send + Sync>,
) -> Result<(), EclatError> {
    let resume_from = tokio::fs::metadata(part)
        .await
        .map(|metadata| metadata.len())
        .unwrap_or(0);

    let mut request = client.get(&task.url);
    if resume_from > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={resume_from}-"));
    }

    let response = request
        .send()
        .await
        .map_err(|error| EclatError::Internal(format!("Réseau : {error}")))?;

    let status = response.status();
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
        let _ = tokio::fs::remove_file(part).await;
        return Err(EclatError::Internal(
            "La reprise du téléchargement a échoué.".to_string(),
        ));
    }
    if !status.is_success() {
        return Err(EclatError::Internal(format!(
            "Le serveur a répondu {} pour {}.",
            status.as_u16(),
            task.label
        )));
    }

    let append = status == reqwest::StatusCode::PARTIAL_CONTENT && resume_from > 0;
    if status == reqwest::StatusCode::PARTIAL_CONTENT {
        let header = response
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|value| value.to_str().ok());
        let Some(start) = header.and_then(content_range_start) else {
            let _ = tokio::fs::remove_file(part).await;
            return Err(EclatError::Internal(
                "Le serveur a renvoyé une plage de téléchargement invalide.".to_string(),
            ));
        };
        if start != resume_from {
            let _ = tokio::fs::remove_file(part).await;
            return Err(EclatError::Internal(
                "La reprise du téléchargement ne correspond pas au fichier attendu.".to_string(),
            ));
        }
    }
    let max_bytes = task.size.unwrap_or(MAX_DOWNLOAD_BYTES);
    if let Some(length) = response.content_length() {
        let already = if append { resume_from } else { 0 };
        if already.saturating_add(length) > max_bytes {
            let _ = tokio::fs::remove_file(part).await;
            return Err(EclatError::Validation(format!(
                "Le fichier {} dépasse la taille autorisée.",
                task.label
            )));
        }
    }
    let mut file = if append {
        tokio::fs::OpenOptions::new()
            .append(true)
            .open(part)
            .await?
    } else {
        tokio::fs::File::create(part).await?
    };

    let mut downloaded = if append { resume_from } else { 0 };
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        if cancel.is_cancelled() {
            drop(file);
            let _ = tokio::fs::remove_file(part).await;
            return Err(EclatError::Cancelled("Téléchargement annulé.".to_string()));
        }
        let chunk = chunk.map_err(|error| EclatError::Internal(format!("Réseau : {error}")))?;
        if downloaded.saturating_add(chunk.len() as u64) > max_bytes {
            drop(file);
            let _ = tokio::fs::remove_file(part).await;
            return Err(EclatError::Validation(format!(
                "Le fichier {} dépasse la taille autorisée.",
                task.label
            )));
        }
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;
        state
            .bytes_downloaded
            .fetch_add(chunk.len() as u64, Ordering::Relaxed);
        emit(state, on_progress);
    }

    file.flush().await?;
    file.sync_all().await?;

    if let Some(expected_size) = task.size {
        if downloaded != expected_size {
            let _ = tokio::fs::remove_file(part).await;
            return Err(EclatError::Validation(format!(
                "Taille incorrecte pour {} : {} au lieu de {}.",
                task.label, downloaded, expected_size
            )));
        }
    }

    Ok(())
}

fn content_range_start(header: &str) -> Option<u64> {
    let value = header.trim().strip_prefix("bytes ")?;
    let (range, _) = value.split_once('/')?;
    let (start, _) = range.split_once('-')?;
    start.trim().parse::<u64>().ok()
}

async fn verify_file(path: &Path, expected: &str) -> Result<bool, EclatError> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha1::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()).eq_ignore_ascii_case(expected))
}

fn part_path(destination: &Path) -> PathBuf {
    let mut value = destination.as_os_str().to_os_string();
    value.push(".part");
    PathBuf::from(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn sha1_hex(bytes: &[u8]) -> String {
        let mut hasher = Sha1::new();
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    }

    #[tokio::test]
    async fn downloads_and_verifies_a_file() {
        let server = MockServer::start().await;
        let body = b"eclat-download-test".to_vec();
        Mock::given(method("GET"))
            .and(path("/file"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let destination = directory.path().join("nested/file.bin");
        let downloader = Downloader::new(2).expect("downloader");
        let progress = Arc::new(|_progress: DownloadProgress| {});
        downloader
            .download_all(
                vec![DownloadTask {
                    url: format!("{}/file", server.uri()),
                    destination: destination.clone(),
                    sha1: Some(sha1_hex(&body)),
                    size: Some(body.len() as u64),
                    label: "test".to_string(),
                }],
                CancellationToken::new(),
                progress,
            )
            .await
            .expect("download");

        assert_eq!(tokio::fs::read(&destination).await.expect("read"), body);
    }

    #[tokio::test]
    async fn rejects_a_corrupted_file() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/file"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"wrong".to_vec()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let destination = directory.path().join("file.bin");
        let downloader = Downloader::new(1).expect("downloader");
        let result = downloader
            .download_all(
                vec![DownloadTask {
                    url: format!("{}/file", server.uri()),
                    destination: destination.clone(),
                    sha1: Some(sha1_hex(b"expected")),
                    size: Some(5),
                    label: "corrompu".to_string(),
                }],
                CancellationToken::new(),
                Arc::new(|_progress: DownloadProgress| {}),
            )
            .await;

        assert!(result.is_err());
        assert!(!destination.exists());
    }

    #[tokio::test]
    async fn resumes_a_partial_file() {
        let server = MockServer::start().await;
        let full = b"0123456789".to_vec();
        Mock::given(method("GET"))
            .and(path("/file"))
            .and(header("range", "bytes=4-"))
            .respond_with(
                ResponseTemplate::new(206)
                    .set_body_bytes(full[4..].to_vec())
                    .insert_header("content-range", "bytes 4-9/10"),
            )
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let destination = directory.path().join("file.bin");
        tokio::fs::write(part_path(&destination), &full[..4])
            .await
            .expect("part");

        let downloader = Downloader::new(1).expect("downloader");
        downloader
            .download_all(
                vec![DownloadTask {
                    url: format!("{}/file", server.uri()),
                    destination: destination.clone(),
                    sha1: Some(sha1_hex(&full)),
                    size: Some(full.len() as u64),
                    label: "reprise".to_string(),
                }],
                CancellationToken::new(),
                Arc::new(|_progress: DownloadProgress| {}),
            )
            .await
            .expect("resume");

        assert_eq!(tokio::fs::read(&destination).await.expect("read"), full);
    }

    #[tokio::test]
    async fn counts_an_existing_valid_file_in_progress() {
        let directory = tempfile::tempdir().expect("temp dir");
        let destination = directory.path().join("already.bin");
        let body = b"already-valid-content".to_vec();
        tokio::fs::write(&destination, &body)
            .await
            .expect("existing file");
        let progress = Arc::new(std::sync::Mutex::new(DownloadProgress::default()));
        let progress_for_callback = Arc::clone(&progress);
        let downloader = Downloader::new(1).expect("downloader");
        downloader
            .download_all(
                vec![DownloadTask {
                    url: "http://127.0.0.1:9/never".to_string(),
                    destination: destination.clone(),
                    sha1: Some(sha1_hex(&body)),
                    size: Some(body.len() as u64),
                    label: "déjà présent".to_string(),
                }],
                CancellationToken::new(),
                Arc::new(move |update: DownloadProgress| {
                    *progress_for_callback.lock().expect("progress") = update;
                }),
            )
            .await
            .expect("existing file should not be downloaded");
        let progress = progress.lock().expect("progress");
        assert_eq!(progress.completed_files, 1);
        assert_eq!(progress.bytes_downloaded, body.len() as u64);
        assert_eq!(progress.bytes_total, body.len() as u64);
    }

    #[tokio::test]
    async fn retries_when_the_downloaded_content_is_corrupted() {
        let server = MockServer::start().await;
        let full = b"expected-good-content".to_vec();
        let wrong = vec![b'x'; full.len()];
        Mock::given(method("GET"))
            .and(path("/flaky"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(wrong))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/flaky"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(full.clone()))
            .mount(&server)
            .await;

        let directory = tempfile::tempdir().expect("temp dir");
        let destination = directory.path().join("flaky.bin");
        let downloader = Downloader::new(1).expect("downloader");
        downloader
            .download_all(
                vec![DownloadTask {
                    url: format!("{}/flaky", server.uri()),
                    destination: destination.clone(),
                    sha1: Some(sha1_hex(&full)),
                    size: Some(full.len() as u64),
                    label: "instable".to_string(),
                }],
                CancellationToken::new(),
                Arc::new(|_progress: DownloadProgress| {}),
            )
            .await
            .expect("second attempt should succeed");
        assert_eq!(tokio::fs::read(&destination).await.expect("read"), full);
    }

    #[tokio::test]
    async fn cancels_before_start() {
        let directory = tempfile::tempdir().expect("temp dir");
        let downloader = Downloader::new(1).expect("downloader");
        let cancel = CancellationToken::new();
        cancel.cancel();
        let result = downloader
            .download_all(
                vec![DownloadTask {
                    url: "http://127.0.0.1:1/never".to_string(),
                    destination: directory.path().join("never.bin"),
                    sha1: None,
                    size: None,
                    label: "annulé".to_string(),
                }],
                cancel,
                Arc::new(|_progress: DownloadProgress| {}),
            )
            .await;
        assert!(matches!(result, Err(EclatError::Cancelled(_))));
    }
}
