//! Thin command wrappers over `services::miteve_api::ApiClient`.

use tauri::State;

use crate::services::{
    config::ConfigState,
    error::AppError,
    miteve_api::ApiClient,
    models::{
        ContainerResponse, ContentRequest, ContentResponse, FullProfileResponse, GenreResponse,
        InsertEpisodesResponse, PageResponse, SeasonRequest, SuggestedContentReportResponse,
        UploadResponse,
    },
};

fn session_client(config: &ConfigState) -> Result<ApiClient, AppError> {
    ApiClient::with_session(&config.snapshot()?)
}

#[tauri::command]
pub async fn get_suggestions(
    config: State<'_, ConfigState>,
    page: u32,
    size: u32,
) -> Result<PageResponse<SuggestedContentReportResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.get_suggestions(page, size).await?)
}

#[tauri::command]
pub async fn get_rejected_suggestions(
    config: State<'_, ConfigState>,
    page: u32,
    size: u32,
) -> Result<PageResponse<SuggestedContentReportResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.get_rejected_suggestions(page, size).await?)
}

#[tauri::command]
pub async fn get_suggestion(
    config: State<'_, ConfigState>,
    id: i64,
) -> Result<SuggestedContentReportResponse, String> {
    let client = session_client(&config)?;
    Ok(client.get_suggestion(id).await?)
}

#[tauri::command]
pub async fn suggestion_exists(
    config: State<'_, ConfigState>,
    tmdb_id: i64,
    content_type_id: i64,
) -> Result<bool, String> {
    let client = session_client(&config)?;
    Ok(client.suggestion_exists(tmdb_id, content_type_id).await?)
}

#[tauri::command]
pub async fn update_suggestion_status(
    config: State<'_, ConfigState>,
    id: i64,
    status_id: i64,
    rejection_reason: Option<String>,
) -> Result<(), String> {
    let client = session_client(&config)?;
    Ok(client
        .update_suggestion_status(id, status_id, rejection_reason)
        .await?)
}

#[tauri::command]
pub async fn get_content_by_tmdb(
    config: State<'_, ConfigState>,
    tmdb_id: i64,
) -> Result<Option<ContentResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.get_content_by_tmdb(tmdb_id).await?)
}

#[tauri::command]
pub async fn get_content(
    config: State<'_, ConfigState>,
    id: String,
) -> Result<ContentResponse, String> {
    let client = session_client(&config)?;
    Ok(client.get_content(&id).await?)
}

#[tauri::command]
pub async fn search_contents(
    config: State<'_, ConfigState>,
    title: String,
    page: u32,
    size: u32,
) -> Result<PageResponse<ContentResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.search_contents(&title, page, size).await?)
}

#[tauri::command]
pub async fn like_content(
    config: State<'_, ConfigState>,
    title: String,
) -> Result<Option<ContentResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.like_content(&title).await?)
}

#[tauri::command]
pub async fn get_containers(
    config: State<'_, ConfigState>,
) -> Result<Vec<ContainerResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.get_containers().await?)
}

#[tauri::command]
pub async fn get_genres(config: State<'_, ConfigState>) -> Result<Vec<GenreResponse>, String> {
    let client = session_client(&config)?;
    Ok(client.get_genres().await?)
}

#[tauri::command]
pub async fn get_profile_main(
    config: State<'_, ConfigState>,
    user_id: String,
) -> Result<FullProfileResponse, String> {
    let client = session_client(&config)?;
    Ok(client.get_profile_main(&user_id).await?)
}

#[tauri::command]
pub async fn create_content(
    config: State<'_, ConfigState>,
    request: ContentRequest,
) -> Result<ContentResponse, String> {
    let client = session_client(&config)?;
    Ok(client.create_content(&request).await?)
}

#[tauri::command]
pub async fn update_content(
    config: State<'_, ConfigState>,
    id: String,
    request: ContentRequest,
) -> Result<ContentResponse, String> {
    let client = session_client(&config)?;
    Ok(client.update_content(&id, &request).await?)
}

#[tauri::command]
pub async fn add_seasons(
    config: State<'_, ConfigState>,
    content_id: String,
    request: SeasonRequest,
) -> Result<InsertEpisodesResponse, String> {
    let client = session_client(&config)?;
    Ok(client.add_seasons(&content_id, &request).await?)
}

#[tauri::command]
pub async fn upload_to_server(
    config: State<'_, ConfigState>,
    filename: String,
) -> Result<UploadResponse, String> {
    let client = session_client(&config)?;
    Ok(client.upload_to_server(&filename).await?)
}

#[tauri::command]
pub async fn verify_dash(
    config: State<'_, ConfigState>,
    slug: String,
    content_type: String,
    tmdb_id: i64,
) -> Result<String, String> {
    let client = session_client(&config)?;
    Ok(client.verify_dash(&slug, &content_type, tmdb_id).await?)
}
