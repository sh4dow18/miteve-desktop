//! Direct SFTP upload of the processed DASH folders to the streaming server,
//! using the same remote layout as miteve-api's upload service:
//! `{remote_root}/{slug}/manifest.mpd` or `{remote_root}/{slug}/season-N/episode-E/`.

use std::net::TcpStream;
use std::path::Path;

use ssh2::{Session, Sftp};

use super::{config::AppConfig, error::AppError};

const DEFAULT_PORT: u16 = 22;
const DEFAULT_REMOTE_ROOT: &str = "/media/sh4dow-server/Miteve/stream";
const TIMEOUT_MS: u32 = 30_000;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadReport {
    pub remote_path: String,
    pub files: usize,
    pub bytes: u64,
}

pub fn upload_dir(
    config: &AppConfig,
    local_dir: &Path,
    remote_rel: &str,
) -> Result<UploadReport, AppError> {
    let host = config
        .ssh_host
        .as_deref()
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .ok_or_else(|| AppError::Config("SSH host is not configured".into()))?;
    let user = config
        .ssh_user
        .as_deref()
        .map(str::trim)
        .filter(|user| !user.is_empty())
        .ok_or_else(|| AppError::Config("SSH user is not configured".into()))?;
    let password = config
        .ssh_password
        .as_deref()
        .filter(|password| !password.is_empty())
        .ok_or_else(|| AppError::Config("SSH password is not configured".into()))?;
    let port = config.ssh_port.unwrap_or(DEFAULT_PORT);
    let root = config
        .remote_root
        .as_deref()
        .map(str::trim)
        .filter(|root| !root.is_empty())
        .unwrap_or(DEFAULT_REMOTE_ROOT)
        .trim_end_matches('/');

    let tcp = TcpStream::connect((host, port))
        .map_err(|e| AppError::Network(format!("cannot reach {host}:{port}: {e}")))?;
    let mut session = Session::new().map_err(|e| AppError::Network(e.to_string()))?;
    session.set_timeout(TIMEOUT_MS);
    session.set_tcp_stream(tcp);
    session
        .handshake()
        .map_err(|e| AppError::Network(format!("SSH handshake failed: {e}")))?;
    session
        .userauth_password(user, password)
        .map_err(|e| AppError::Auth(format!("SSH authentication failed: {e}")))?;
    if !session.authenticated() {
        return Err(AppError::Auth("SSH authentication failed".into()));
    }
    let sftp = session
        .sftp()
        .map_err(|e| AppError::Network(format!("SFTP unavailable: {e}")))?;

    let remote_base = format!("{root}/{remote_rel}");
    ensure_dir(&sftp, &remote_base)?;

    let mut files = 0usize;
    let mut bytes = 0u64;
    upload_tree(&sftp, local_dir, &remote_base, &mut files, &mut bytes)?;
    Ok(UploadReport { remote_path: remote_base, files, bytes })
}

fn ensure_dir(sftp: &Sftp, path: &str) -> Result<(), AppError> {
    if path.is_empty() || path == "/" {
        return Ok(());
    }
    if sftp.stat(Path::new(path)).is_ok() {
        return Ok(());
    }
    let parent = path.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("");
    ensure_dir(sftp, if parent.is_empty() { "/" } else { parent })?;
    if let Err(error) = sftp.mkdir(Path::new(path), 0o755) {
        // Another process may have created it in the meantime.
        if sftp.stat(Path::new(path)).is_err() {
            return Err(AppError::Network(format!("cannot create remote dir {path}: {error}")));
        }
    }
    Ok(())
}

fn upload_tree(
    sftp: &Sftp,
    dir: &Path,
    remote: &str,
    files: &mut usize,
    bytes: &mut u64,
) -> Result<(), AppError> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let remote_path = format!("{remote}/{name}");
        if path.is_dir() {
            ensure_dir(sftp, &remote_path)?;
            upload_tree(sftp, &path, &remote_path, files, bytes)?;
        } else {
            let mut local = std::fs::File::open(&path)?;
            let mut remote_file = sftp.create(Path::new(&remote_path)).map_err(|e| {
                AppError::Network(format!("cannot create remote file {remote_path}: {e}"))
            })?;
            let copied = std::io::copy(&mut local, &mut remote_file)?;
            *files += 1;
            *bytes += copied;
        }
    }
    Ok(())
}
