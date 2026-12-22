use std::{fs, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use super::error::AppError;

const CONFIG_FILE: &str = "config.json";

/// Runtime configuration owned by the Rust core; the webview only sees it
/// through the `get_config`/`set_config` commands.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub api_base_url: Option<String>,
    pub tmdb_api_key: Option<String>,
    pub ssh_host: Option<String>,
    pub ssh_port: Option<u16>,
    pub ssh_user: Option<String>,
    pub remote_root: Option<String>,
    /// Never written to config.json: stored in the OS keychain.
    #[serde(skip)]
    pub ssh_password: Option<String>,
}

pub struct ConfigState(Mutex<AppConfig>);

impl ConfigState {
    pub fn load(app: &AppHandle) -> Result<Self, AppError> {
        let path = config_path(app)?;
        let config = match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw)
                .map_err(|e| AppError::Config(format!("invalid config file: {e}")))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => AppConfig::default(),
            Err(e) => return Err(AppError::Io(e)),
        };
        let mut config: AppConfig = config;
        config.ssh_password = load_ssh_password().or_else(|| {
            std::env::var("MITEVE_SSH_PASSWORD")
                .ok()
                .filter(|password| !password.is_empty())
        });
        Ok(Self(Mutex::new(config)))
    }

    pub fn snapshot(&self) -> Result<AppConfig, AppError> {
        self.0
            .lock()
            .map(|config| config.clone())
            .map_err(|_| AppError::Config("config state poisoned".into()))
    }

    pub fn replace(&self, next: AppConfig) -> Result<AppConfig, AppError> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| AppError::Config("config state poisoned".into()))?;
        *guard = next.clone();
        Ok(next)
    }
}

pub fn save(app: &AppHandle, config: &AppConfig) -> Result<(), AppError> {
    if let Some(password) = &config.ssh_password {
        store_ssh_password(password)?;
    }
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let raw = serde_json::to_string_pretty(config)
        .map_err(|e| AppError::Config(e.to_string()))?;
    fs::write(path, raw)?;
    Ok(())
}

fn config_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Config(e.to_string()))?;
    Ok(dir.join(CONFIG_FILE))
}

const KEYCHAIN_SERVICE: &str = "miteve-desktop";
const SSH_PASSWORD_ACCOUNT: &str = "ssh-password";

fn ssh_entry() -> Result<keyring::Entry, AppError> {
    keyring::Entry::new(KEYCHAIN_SERVICE, SSH_PASSWORD_ACCOUNT)
        .map_err(|e| AppError::Config(format!("keychain unavailable: {e}")))
}

pub fn load_ssh_password() -> Option<String> {
    ssh_entry().ok()?.get_password().ok()
}

pub fn store_ssh_password(password: &str) -> Result<(), AppError> {
    let entry = ssh_entry()?;
    if password.is_empty() {
        let _ = entry.delete_credential();
        Ok(())
    } else {
        entry
            .set_password(password)
            .map_err(|e| AppError::Config(format!("could not store the SSH password: {e}")))
    }
}
