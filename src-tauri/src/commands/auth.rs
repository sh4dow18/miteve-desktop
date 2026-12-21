//! Session commands: login, logout and boot-time session restore.

use tauri::State;

use crate::services::{
    auth::{self, SessionInfo},
    config::ConfigState,
    miteve_api::ApiClient,
};

#[tauri::command]
pub async fn login(
    config: State<'_, ConfigState>,
    email: String,
    password: String,
) -> Result<SessionInfo, String> {
    let snapshot = config.snapshot()?;
    let client = ApiClient::new(&snapshot)?;
    let token = client.login(&email, &password).await?;
    let session = auth::decode(&token)?;
    auth::save_token(&token)?;
    Ok(session)
}

#[tauri::command]
pub fn logout() -> Result<(), String> {
    auth::clear_token()?;
    Ok(())
}

#[tauri::command]
pub fn get_session() -> Result<Option<SessionInfo>, String> {
    auth::current_session().map_err(Into::into)
}
