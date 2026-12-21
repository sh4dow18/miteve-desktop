use tauri::State;

use crate::services::{config::ConfigState, tmdb, tmdb::TmdbDetails};

#[tauri::command]
pub async fn get_tmdb_details(
    config: State<'_, ConfigState>,
    tmdb_id: i64,
    content_type: String,
) -> Result<TmdbDetails, String> {
    let snapshot = config.snapshot()?;
    Ok(tmdb::fetch_details(&snapshot, tmdb_id, &content_type).await?)
}
