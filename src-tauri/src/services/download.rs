//! Streaming file download with parity to miteve-api's download flow:
//! browser headers, curl fallback on blocked HTTP statuses, and HTML /
//! tiny-file validation of the result.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

use super::error::AppError;

const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
const CURL_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";
const HTML_CHECK_MAX: u64 = 5 * 1024 * 1024;
const TINY_FILE_MAX: u64 = 50 * 1024;
const CURL_FALLBACK_STATUSES: [u16; 4] = [404, 403, 429, 520];
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadReport {
    pub path: PathBuf,
    pub bytes: u64,
    pub used_curl: bool,
}

/// Same extension decision as the API: explicit media extensions win,
/// anything else is treated as an archive.
pub fn decide_extension(url: &str) -> &'static str {
    let lower = url.to_lowercase();
    if lower.contains(".m3u8") {
        ".m3u8"
    } else if lower.contains(".mp4") {
        ".mp4"
    } else if lower.contains(".mkv") {
        ".mkv"
    } else {
        ".rar"
    }
}

pub async fn download_to_file(
    url: &str,
    dest: &Path,
    referer: Option<&str>,
    progress: Option<&(dyn Fn(u64, Option<u64>) + Sync)>,
) -> Result<DownloadReport, AppError> {
    if url.starts_with("magnet:") {
        return Err(AppError::Unavailable(
            "torrent downloads are handled by the torrent fallback, not this downloader".into(),
        ));
    }
    let url = url.trim();
    if url.is_empty() {
        return Err(AppError::Config("download URL is empty".into()));
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let referer = referer.unwrap_or("https://www.google.com/");
    let client = reqwest::Client::builder()
        .user_agent(BROWSER_UA)
        .timeout(DOWNLOAD_TIMEOUT)
        .build()
        .map_err(|e| AppError::Network(e.to_string()))?;

    let response = client
        .get(url)
        .header("Accept", "*/*")
        .header("Accept-Language", "es-ES,es;q=0.9")
        .header("Referer", referer)
        .send()
        .await;
    let response = match response {
        Ok(response) => response,
        Err(error) => return Err(AppError::Network(error.to_string())),
    };

    let status = response.status();
    let mut used_curl = false;
    let bytes = if status.is_success() {
        stream_to_part(response, dest, progress).await?
    } else if CURL_FALLBACK_STATUSES.contains(&status.as_u16()) {
        used_curl = true;
        curl_download(url, dest)?
    } else {
        return Err(AppError::Network(format!("download HTTP {status}")));
    };

    let part = part_path(dest);
    if let Err(error) = validate(&part, bytes) {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(error);
    }
    tokio::fs::rename(&part, dest).await?;
    Ok(DownloadReport { path: dest.to_path_buf(), bytes, used_curl })
}

fn part_path(dest: &Path) -> PathBuf {
    let file_name = dest
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".into());
    dest.with_file_name(format!("{file_name}.part"))
}

async fn stream_to_part(
    response: reqwest::Response,
    dest: &Path,
    progress: Option<&(dyn Fn(u64, Option<u64>) + Sync)>,
) -> Result<u64, AppError> {
    let part = part_path(dest);
    let mut response = response;
    let total_size = response.content_length();
    let mut file = tokio::fs::File::create(&part).await?;
    let mut total: u64 = 0;
    let mut last_reported: u64 = 0;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?
    {
        file.write_all(&chunk).await?;
        total += chunk.len() as u64;
        if let Some(callback) = progress {
            let finished = total_size.is_some_and(|size| total >= size);
            if total - last_reported >= 8 * 1024 * 1024 || finished {
                last_reported = total;
                callback(total, total_size);
            }
        }
    }
    file.flush().await?;
    Ok(total)
}

/// Mirrors the API's `curl -s -L -A ... -o <target> <url>` fallback, with the
/// same 10 minute budget: the child is killed when it runs out.
fn curl_download(url: &str, dest: &Path) -> Result<u64, AppError> {
    let part = part_path(dest);
    let mut child = Command::new("curl")
        .args(["-s", "-L", "-A", CURL_UA, "-o"])
        .arg(&part)
        .arg(url)
        .spawn()
        .map_err(|e| AppError::Network(format!("curl is not available: {e}")))?;

    let started = Instant::now();
    loop {
        match child.try_wait().map_err(|e| AppError::Network(e.to_string()))? {
            Some(status) => {
                if !status.success() {
                    let _ = std::fs::remove_file(&part);
                    return Err(AppError::Network(format!("curl download failed ({status})")));
                }
                break;
            }
            None if started.elapsed() > DOWNLOAD_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&part);
                return Err(AppError::Unavailable("curl download timed out".into()));
            }
            None => std::thread::sleep(Duration::from_millis(500)),
        }
    }

    let bytes = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if bytes == 0 {
        let _ = std::fs::remove_file(&part);
        return Err(AppError::Unavailable("curl produced an empty file".into()));
    }
    Ok(bytes)
}

/// Same guards as the API: an HTML page or a tiny Mediafire stub is a failed
/// download, not content.
fn validate(part: &Path, size: u64) -> Result<(), AppError> {
    if size == 0 {
        return Err(AppError::Unavailable("the downloaded file is empty".into()));
    }
    if size < HTML_CHECK_MAX {
        let mut head = [0u8; 2048];
        let read = {
            use std::io::Read as _;
            std::fs::File::open(part)?.read(&mut head)?
        };
        let head = String::from_utf8_lossy(&head[..read]).to_lowercase();
        if head.contains("<html") || head.contains("<!doctype") || head.contains("<head") {
            return Err(AppError::Unavailable(format!(
                "Descarga resultó en HTML ({size} bytes) - probablemente el enlace directo expiró"
            )));
        }
        if size < TINY_FILE_MAX && head.contains("mediafire") {
            return Err(AppError::Unavailable(format!(
                "Archivo muy pequeño ({size} bytes) - probablemente Mediafire devolvió una página"
            )));
        }
    }
    Ok(())
}

const VIDEO_EXTENSIONS: [&str; 7] = ["mp4", "mkv", "avi", "mov", "wmv", "flv", "webm"];
const TORRENT_TIMEOUT: Duration = Duration::from_secs(60 * 60);

pub fn is_torrent_url(url: &str) -> bool {
    url.starts_with("magnet:") || url.to_lowercase().contains(".torrent")
}

/// Port of the API's aria2c fallback: download the torrent, keep the largest
/// video file, and place it in the canonical content layout.
pub async fn download_torrent(
    url: &str,
    workdir: &Path,
    folder_slug: &str,
    series: bool,
    season: Option<u32>,
    episode: Option<u32>,
    progress: Option<&(dyn Fn(&str) + Sync)>,
) -> Result<PathBuf, AppError> {
    let available = tokio::process::Command::new("aria2c")
        .arg("--version")
        .output()
        .await
        .map(|output| output.status.success())
        .unwrap_or(false);
    if !available {
        return Err(AppError::Unavailable(
            "aria2c no instalado (requerido para descargas torrent)".into(),
        ));
    }

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp = workdir.join(format!("torrent-{stamp}"));
    tokio::fs::create_dir_all(&temp).await?;

    let mut command = tokio::process::Command::new("aria2c");
    command
        .arg("--seed-time=0")
        .arg("--summary-interval=5")
        // Abort a dead torrent (no peers) instead of hanging forever.
        .arg("--bt-stop-timeout=60")
        .arg("--dir")
        .arg(&temp)
        .arg("--allow-overwrite=true");
    if url.starts_with("magnet:") {
        command.arg("--auto-file-renaming=false");
    }
    command.arg(url);

    let mut child = command
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| AppError::Network(format!("aria2c: {e}")))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::Network("aria2c: sin stdout".into()))?;
    let stderr_handle = child.stderr.take();
    let mut lines = tokio::io::BufReader::new(stdout).lines();

    let stream = async {
        let read_stderr = async {
            let mut stderr = String::new();
            if let Some(mut handle) = stderr_handle {
                let _ = tokio::io::AsyncReadExt::read_to_string(&mut handle, &mut stderr).await;
            }
            stderr
        };
        let (stderr, status) = tokio::join!(read_stderr, async {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(progress) = progress {
                    progress(line.trim());
                }
            }
            child.wait().await
        });
        (stderr, status)
    };

    let (stderr, status) = tokio::time::timeout(TORRENT_TIMEOUT, stream)
        .await
        .map_err(|_| AppError::Unavailable("timeout descargando torrent (60 min)".into()))?;
    let status = status.map_err(|e| AppError::Network(format!("aria2c: {e}")))?;
    if !status.success() {
        let mut stderr = stderr;
        stderr.truncate(500);
        let _ = tokio::fs::remove_dir_all(&temp).await;
        let detail = if stderr.trim().is_empty() {
            "sin salida de error (¿torrent sin pares/semillas o descarga detenida?)".to_string()
        } else {
            stderr.trim().chars().take(600).collect::<String>()
        };
        return Err(AppError::Unavailable(format!("aria2c falló: {detail}")));
    }

    let video = largest_video(&temp)?;
    let dest = if series {
        let season = season.unwrap_or(1);
        let episode = episode.unwrap_or(1);
        workdir
            .join(folder_slug)
            .join(format!("season-{season}"))
            .join(format!("episode-{episode}.mp4"))
    } else {
        workdir.join(format!("{folder_slug}.mp4"))
    };
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    if tokio::fs::rename(&video, &dest).await.is_err() {
        tokio::fs::copy(&video, &dest).await?;
        let _ = tokio::fs::remove_file(&video).await;
    }
    let _ = tokio::fs::remove_dir_all(&temp).await;
    Ok(dest)
}

fn largest_video(dir: &Path) -> Result<PathBuf, AppError> {
    let mut best: Option<(u64, PathBuf)> = None;
    collect_videos(dir, &mut best)?;
    best.map(|(_, path)| path)
        .ok_or_else(|| AppError::NotFound("el torrent no contiene archivos de video".into()))
}

fn collect_videos(dir: &Path, best: &mut Option<(u64, PathBuf)>) -> Result<(), AppError> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_videos(&path, best)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if VIDEO_EXTENSIONS.contains(&ext.to_lowercase().as_str()) {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if best.as_ref().map(|(s, _)| size > *s).unwrap_or(true) {
                    *best = Some((size, path));
                }
            }
        }
    }
    Ok(())
}
