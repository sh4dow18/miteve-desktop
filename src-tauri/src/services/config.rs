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
