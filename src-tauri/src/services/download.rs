//! Streaming file download with basic source validation (HTML pages and
//! suspiciously small files are rejected before they reach the workdir).

use std::path::{Path, PathBuf};

use tokio::io::AsyncWriteExt;

use super::error::AppError;

const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const MIN_BYTES: u64 = 1024;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadReport {
    pub path: PathBuf,
    pub bytes: u64,
}

pub async fn download_to_file(url: &str, dest: &Path) -> Result<DownloadReport, AppError> {
    if url.starts_with("magnet:") {
        return Err(AppError::Unavailable("torrent downloads are not supported by the desktop pipeline yet".into()));
    }

    let client = reqwest::Client::builder()
        .user_agent(BROWSER_UA)
        .build()
        .unwrap_or_default();
    let mut response = client
        .get(url)
        .header("Referer", "https://www.google.com/")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Network(format!("download HTTP {}", response.status())));
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_lowercase();
    if content_type.contains("text/html") {
        return Err(AppError::Unavailable(
            "the source returned an HTML page instead of a file".into(),
        ));
    }

    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let file_name = dest
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".into());
    let part = dest.with_file_name(format!("{file_name}.part"));

    let mut file = tokio::fs::File::create(&part).await?;
    let mut total: u64 = 0;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?
    {
        file.write_all(&chunk).await?;
        total += chunk.len() as u64;
    }
    file.flush().await?;
    drop(file);

    if total < MIN_BYTES {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(AppError::Unavailable(
            "the downloaded file is suspiciously small".into(),
        ));
    }

    tokio::fs::rename(&part, dest).await?;
    Ok(DownloadReport { path: dest.to_path_buf(), bytes: total })
}
