use tauri::{AppHandle, State};

use crate::services::config::{self, AppConfig, ConfigState};

#[tauri::command]
pub fn get_config(state: State<'_, ConfigState>) -> Result<AppConfig, String> {
    state.snapshot().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_config(
    app: AppHandle,
    state: State<'_, ConfigState>,
    next: AppConfig,
) -> Result<AppConfig, String> {
    let saved = state.replace(next).map_err(|e| e.to_string())?;
    config::save(&app, &saved).map_err(|e| e.to_string())?;
    Ok(saved)
}
