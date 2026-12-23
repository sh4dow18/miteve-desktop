//! Upload of processed DASH folders to the streaming server over plain SSH,
//! mirroring what miteve-api does with `scp`/`ssh` shell commands. Instead of
//! spawning external tools (no sshpass on Windows), the SSH channel is driven
//! with the scp sink protocol: `scp -t <remote dir>` over an exec channel.

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ssh2::{MethodType, Session};

use super::{config::AppConfig, error::AppError};

const DEFAULT_REMOTE_ROOT: &str = "/media/sh4dow-server/Miteve/stream";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadReport {
    pub remote_path: String,
    pub files: u64,
    pub bytes: u64,
}

fn connect(config: &AppConfig) -> Result<Session, AppError> {
    let host = config
        .ssh_host
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Config("SSH host is not configured".into()))?;
    let user = config
        .ssh_user
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Config("SSH user is not configured".into()))?;
    let password = config
        .ssh_password
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Config("SSH password is not configured".into()))?;
    let port = config.ssh_port.unwrap_or(22);

    let address = (host, port)
        .to_socket_addrs()
        .map_err(|e| AppError::Network(format!("cannot resolve {host}:{port}: {e}")))?
        .next()
        .ok_or_else(|| AppError::Network(format!("no address for {host}:{port}")))?;
    let tcp = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)
        .map_err(|e| AppError::Network(format!("cannot connect to {host}:{port}: {e}")))?;
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(120)));

    let mut session = Session::new().map_err(|e| AppError::Network(e.to_string()))?;
    // The streaming server only offers modern algorithms (curve25519/ecdh KEX,
    // rsa-sha2/ed25519 host keys, aes-gcm/ctr ciphers): list them explicitly so
    // the bundled libssh2 negotiates an intersection instead of failing with
    // "Unable to exchange encryption keys".
    let set_pref = |method_type: MethodType, prefs: &str| {
        session
            .method_pref(method_type, prefs)
            .map_err(|e| AppError::Config(format!("cannot set SSH method preferences: {e}")))
    };
    set_pref(
        MethodType::Kex,
        "curve25519-sha256@libssh.org,curve25519-sha256,ecdh-sha2-nistp256,ecdh-sha2-nistp384,ecdh-sha2-nistp521",
    )?;
    set_pref(
        MethodType::HostKey,
        "ssh-ed25519,ecdsa-sha2-nistp256,rsa-sha2-512,rsa-sha2-256",
    )?;
    set_pref(
        MethodType::CryptCs,
        "aes256-gcm@openssh.com,aes128-gcm@openssh.com,aes256-ctr,aes128-ctr",
    )?;
    set_pref(
        MethodType::CryptSc,
        "aes256-gcm@openssh.com,aes128-gcm@openssh.com,aes256-ctr,aes128-ctr",
    )?;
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
    Ok(session)
}

fn exec(session: &Session, command: &str) -> Result<String, AppError> {
    let mut channel = session
        .channel_session()
        .map_err(|e| AppError::Network(e.to_string()))?;
    channel
        .exec(command)
        .map_err(|e| AppError::Network(format!("cannot run remote command: {e}")))?;
    let mut output = String::new();
    let _ = channel.read_to_string(&mut output);
    channel
        .wait_close()
        .map_err(|e| AppError::Network(e.to_string()))?;
    let code = channel.exit_status().unwrap_or(-1);
    if code != 0 {
        return Err(AppError::Unavailable(format!(
            "remote command failed ({code}): {command}\n{output}"
        )));
    }
    Ok(output)
}

fn ensure_dir(session: &Session, dir: &str) -> Result<(), AppError> {
    exec(session, &format!("mkdir -p \"{}\"", dir.replace('"', "\\\""))).map(|_| ())
}

fn read_ack(channel: &mut ssh2::Channel) -> Result<(), AppError> {
    let mut byte = [0u8; 1];
    channel
        .read_exact(&mut byte)
        .map_err(|e| AppError::Network(format!("scp: no response from server: {e}")))?;
    match byte[0] {
        0 => Ok(()),
        code @ (1 | 2) => {
            let mut message = Vec::new();
            let _ = channel.read_to_end(&mut message);
            Err(AppError::Unavailable(format!(
                "scp error {code}: {}",
                String::from_utf8_lossy(&message).trim()
            )))
        }
        other => Err(AppError::Network(format!("scp: unexpected response byte {other}"))),
    }
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect()
}

fn upload_file(session: &Session, local: &Path, remote_dir: &str) -> Result<u64, AppError> {
    let mut file = File::open(local)?;
    let size = file.metadata()?.len();
    let name = sanitize_name(&local.file_name().unwrap_or_default().to_string_lossy());

    let mut channel = session
        .channel_session()
        .map_err(|e| AppError::Network(e.to_string()))?;
    channel
        .exec(&format!("scp -t \"{}\"", remote_dir.replace('"', "\\\"")))
        .map_err(|e| AppError::Network(format!("cannot start scp: {e}")))?;
    read_ack(&mut channel)?;

    channel
        .write_all(format!("C0644 {size} {name}\n").as_bytes())
        .map_err(|e| AppError::Network(e.to_string()))?;
    read_ack(&mut channel)?;

    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        channel
            .write_all(&buffer[..read])
            .map_err(|e| AppError::Network(e.to_string()))?;
    }
    channel
        .write_all(&[0u8])
        .map_err(|e| AppError::Network(e.to_string()))?;
    read_ack(&mut channel)?;

    channel
        .send_eof()
        .map_err(|e| AppError::Network(e.to_string()))?;
    channel
        .wait_close()
        .map_err(|e| AppError::Network(e.to_string()))?;
    let code = channel.exit_status().unwrap_or(-1);
    if code != 0 {
        return Err(AppError::Unavailable(format!("scp exited with code {code}")));
    }
    Ok(size)
}

fn collect_files(root: &Path, current: &Path, out: &mut Vec<PathBuf>) -> Result<(), AppError> {
    for entry in std::fs::read_dir(current)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

fn sanitize_rel(rel: &str) -> Result<String, AppError> {
    let trimmed = rel.trim().trim_matches('/');
    if trimmed.is_empty() || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(AppError::Config(format!("invalid remote path: {rel}")));
    }
    Ok(trimmed.to_string())
}

/// Uploads every file under `local_dir` into `{remote_root}/{remote_rel}/`,
/// recreating the local folder structure.
pub fn upload_dir(
    config: &AppConfig,
    local_dir: &Path,
    remote_rel: &str,
) -> Result<UploadReport, AppError> {
    if !local_dir.is_dir() {
        return Err(AppError::NotFound(format!(
            "nothing to upload at {}",
            local_dir.display()
        )));
    }
    let rel = sanitize_rel(remote_rel)?;
    let remote_root = config
        .remote_root
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_REMOTE_ROOT)
        .trim_end_matches('/')
        .to_string();
    let remote_base = format!("{remote_root}/{rel}");

    let session = connect(config)?;

    let mut files = Vec::new();
    collect_files(local_dir, local_dir, &mut files)?;
    if files.is_empty() {
        return Err(AppError::NotFound("no files to upload".into()));
    }

    let mut bytes = 0u64;
    for file in &files {
        let parent_rel = file
            .parent()
            .and_then(|parent| parent.strip_prefix(local_dir).ok())
            .map(|parent| parent.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let remote_dir = if parent_rel.is_empty() {
            remote_base.clone()
        } else {
            format!("{remote_base}/{parent_rel}")
        };
        ensure_dir(&session, &remote_dir)?;
        bytes += upload_file(&session, file, &remote_dir)?;
    }

    Ok(UploadReport {
        remote_path: remote_base,
        files: files.len() as u64,
        bytes,
    })
}

/// Checks whether a path exists on the streaming server (`test -f` / `test -d`).
pub fn remote_path_exists(
    config: &AppConfig,
    remote_rel: &str,
    is_dir: bool,
) -> Result<bool, AppError> {
    let session = connect(config)?;
    let remote_root = config
        .remote_root
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_REMOTE_ROOT)
        .trim_end_matches('/');
    let path = format!("{remote_root}/{}", remote_rel.trim_start_matches('/'));
    let flag = if is_dir { "-d" } else { "-f" };
    let output = exec(
        &session,
        &format!(
            "test {flag} \"{}\" && echo EXISTS || echo MISSING",
            path.replace('"', "\\\"")
        ),
    )?;
    Ok(output.contains("EXISTS"))
}
