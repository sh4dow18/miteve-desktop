//! Uploads finished DASH folders to the streaming server using the system
//! OpenSSH tools (ssh/scp) - the same approach as miteve-api's UploadService -
//! because the bundled libssh2 cannot negotiate the server's modern KEX
//! algorithms (it only offers diffie-hellman-group*, the server only
//! curve25519/ecdh/post-quantum).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{config::AppConfig, error::AppError};

const DEFAULT_REMOTE_ROOT: &str = "/media/sh4dow-server/Miteve/stream";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadReport {
    pub remote_path: String,
    pub files: usize,
    pub bytes: u64,
}

struct SshSettings {
    host: String,
    port: u16,
    user: String,
    password: Option<String>,
    root: String,
}

fn required(value: Option<&str>, label: &str) -> Result<String, AppError> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AppError::Config(format!("{label} is not configured")))
}

fn settings(config: &AppConfig) -> Result<SshSettings, AppError> {
    Ok(SshSettings {
        host: required(config.ssh_host.as_deref(), "SSH host")?,
        port: config.ssh_port.unwrap_or(22),
        user: required(config.ssh_user.as_deref(), "SSH user")?,
        password: config.ssh_password.clone().filter(|password| !password.is_empty()),
        root: config
            .remote_root
            .as_deref()
            .map(str::trim)
            .filter(|root| !root.is_empty())
            .unwrap_or(DEFAULT_REMOTE_ROOT)
            .trim_end_matches('/')
            .to_string(),
    })
}

/// Askpass helper: OpenSSH reads the password from this script's stdout.
/// The password travels through an env var, never the command line.
fn askpass_script() -> Result<PathBuf, AppError> {
    let path = std::env::temp_dir().join(format!("miteve-askpass-{}.cmd", std::process::id()));
    let mut file = std::fs::File::create(&path)?;
    writeln!(file, "@echo off")?;
    writeln!(file, "echo %MITEVE_SSH_PASSWORD%")?;
    Ok(path)
}

fn known_hosts_null() -> &'static str {
    if cfg!(windows) {
        "NUL"
    } else {
        "/dev/null"
    }
}

fn prepare(command: &mut Command, settings: &SshSettings, askpass: Option<&Path>) {
    match (&settings.password, askpass) {
        (Some(password), Some(askpass)) => {
            command
                .env("MITEVE_SSH_PASSWORD", password)
                .env("SSH_ASKPASS", askpass)
                .env("SSH_ASKPASS_REQUIRE", "force")
                .env("DISPLAY", "localhost:0");
        }
        _ => {
            command.args(["-o", "BatchMode=yes"]);
        }
    }
}

fn run(mut command: Command, what: &str) -> Result<String, AppError> {
    let output = command
        .output()
        .map_err(|e| AppError::Network(format!("{what} failed to run: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr.trim().chars().take(600).collect();
        return Err(AppError::Unavailable(format!("{what} exited with an error: {tail}")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn ssh_command(settings: &SshSettings, remote_command: &str) -> Command {
    let mut command = Command::new("ssh");
    command
        .arg("-p")
        .arg(settings.port.to_string())
        .args(["-o", "StrictHostKeyChecking=no"])
        .args(["-o", &format!("UserKnownHostsFile={}", known_hosts_null())])
        .arg(format!("{}@{}", settings.user, settings.host))
        .arg(remote_command);
    command
}

fn sanitize_rel(remote_rel: &str) -> Result<String, AppError> {
    let trimmed = remote_rel.trim().trim_matches('/');
    if trimmed.is_empty() || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(AppError::Config(format!("invalid remote path: {remote_rel}")));
    }
    for segment in trimmed.split('/') {
        let valid = !segment.is_empty()
            && segment != "."
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
        if !valid {
            return Err(AppError::Config(format!("invalid remote path: {remote_rel}")));
        }
    }
    Ok(trimmed.to_string())
}

fn collect_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        if let Ok(entries) = std::fs::read_dir(&current) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    files.push(path);
                }
            }
        }
    }
    files
}

/// Uploads `local_dir` so it lands at `{remote_root}/{remote_rel}`: the parent
/// remote folder is created with `mkdir -p` and the folder is copied with
/// `scp -r` (the local folder name is the last segment of `remote_rel`).
pub fn upload_dir(
    config: &AppConfig,
    local_dir: &Path,
    remote_rel: &str,
) -> Result<UploadReport, AppError> {
    if !local_dir.is_dir() {
        return Err(AppError::Config(format!(
            "upload source folder not found: {}",
            local_dir.display()
        )));
    }
    let settings = settings(config)?;
    let rel = sanitize_rel(remote_rel)?;
    let parent_rel = rel.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("");
    let remote_parent = if parent_rel.is_empty() {
        settings.root.clone()
    } else {
        format!("{}/{}", settings.root, parent_rel)
    };
    let remote_path = format!("{}/{}", settings.root, rel);
    let askpass = match settings.password {
        Some(_) => Some(askpass_script()?),
        None => None,
    };

    let mut mkdir = ssh_command(&settings, &format!("mkdir -p \"{remote_parent}\""));
    prepare(&mut mkdir, &settings, askpass.as_deref());
    run(mkdir, "ssh mkdir")?;

    let files = collect_files(local_dir);
    let bytes: u64 = files
        .iter()
        .filter_map(|file| std::fs::metadata(file).ok())
        .map(|meta| meta.len())
        .sum();

    let mut scp = Command::new("scp");
    scp.arg("-r")
        .arg("-P")
        .arg(settings.port.to_string())
        .args(["-o", "StrictHostKeyChecking=no"])
        .args(["-o", &format!("UserKnownHostsFile={}", known_hosts_null())])
        .arg(local_dir)
        .arg(format!("{}@{}:{}/", settings.user, settings.host, remote_parent));
    prepare(&mut scp, &settings, askpass.as_deref());
    run(scp, "scp upload")?;

    if let Some(askpass) = askpass {
        let _ = std::fs::remove_file(askpass);
    }

    Ok(UploadReport {
        remote_path,
        files: files.len(),
        bytes,
    })
}

/// Checks a remote file (or directory) under the configured remote root.
pub fn remote_path_exists(
    config: &AppConfig,
    remote_rel: &str,
    is_dir: bool,
) -> Result<bool, AppError> {
    let settings = settings(config)?;
    let rel = sanitize_rel(remote_rel)?;
    let path = format!("{}/{}", settings.root, rel);
    let flag = if is_dir { "-d" } else { "-f" };
    let askpass = match settings.password {
        Some(_) => Some(askpass_script()?),
        None => None,
    };
    let mut command = ssh_command(
        &settings,
        &format!("test {flag} \"{path}\" && echo EXISTS || echo MISSING"),
    );
    prepare(&mut command, &settings, askpass.as_deref());
    let output = run(command, "ssh test")?;
    if let Some(askpass) = askpass {
        let _ = std::fs::remove_file(askpass);
    }
    Ok(output.contains("EXISTS"))
}
