//! Wire models mirroring the miteve-api DTOs (Kotlin `dtos/`).
//!
//! Only the fields the desktop app consumes are declared; serde ignores the
//! rest of each payload. Requests (`Serialize`) match the API exactly.

use serde::{Deserialize, Serialize};

/// Spring `Page` envelope. The item list lives in `content`, not `items`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResponse<T> {
    pub content: Vec<T>,
    #[serde(default)]
    pub total_pages: u32,
    #[serde(default)]
    pub total_elements: u64,
    #[serde(default)]
    pub number: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedContentReportResponse {
    pub id: i64,
    pub message: String,
    pub reported_at: String,
    pub user_id: i64,
    pub user_email: String,
    pub status_id: i64,
    pub status_name: String,
    pub tmdb_id: i64,
    pub content_type_name: String,
    pub rejection_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSuggestedContentReportStatusRequest {
    pub status_id: i64,
    pub rejection_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentRequest {
    pub tmdb_id: i64,
    pub title: String,
    pub year: i16,
    pub tagline: Option<String>,
    pub description: String,
    pub rating: f32,
    pub age: i16,
    pub cover: String,
    pub background: String,
    pub trailer: String,
    pub trailer_duration: i32,
    pub end_time: Option<i32>,
    pub coming_soon: bool,
    pub note: Option<String>,
    pub type_id: i64,
    pub genres_list: Vec<i64>,
    pub container_id: i64,
    pub container_position: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MiniContainerResponse {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenreResponse {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerElementResponse {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub position: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerResponse {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub elements_list: Vec<ContainerElementResponse>,
}

/// Minimal season view used to detect already-registered seasons.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonLiteResponse {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub season_number: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentResponse {
    pub id: String,
    #[serde(default)]
    pub tmdb_id: i64,
    pub title: String,
    #[serde(default)]
    pub year: i16,
    #[serde(default)]
    pub tagline: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rating: f32,
    #[serde(default)]
    pub age: i16,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub background: String,
    #[serde(default)]
    pub trailer: String,
    #[serde(default)]
    pub trailer_duration: i32,
    #[serde(default)]
    pub end_time: Option<i32>,
    #[serde(default)]
    pub coming_soon: bool,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub container: Option<MiniContainerResponse>,
    #[serde(default)]
    pub position: Option<i16>,
    #[serde(default)]
    pub genres_list: Vec<GenreResponse>,
    #[serde(default)]
    pub seasons_list: Vec<SeasonLiteResponse>,
}

impl ContentResponse {
    /// Rebuilds the full-replacement payload used by `PUT /contents/{id}`.
    /// The API exposes the type as a name, so it is mapped back to its id.
    pub fn to_request(&self, coming_soon: bool) -> ContentRequest {
        let type_name = self.r#type.to_lowercase();
        let type_id = if type_name.contains("serie") || type_name.contains("tv") {
            2
        } else {
            1
        };
        ContentRequest {
            tmdb_id: self.tmdb_id,
            title: self.title.clone(),
            year: self.year,
            tagline: self.tagline.clone(),
            description: self.description.clone(),
            rating: self.rating,
            age: self.age,
            cover: self.cover.clone(),
            background: self.background.clone(),
            trailer: self.trailer.clone(),
            trailer_duration: self.trailer_duration,
            end_time: self.end_time,
            coming_soon,
            note: self.note.clone(),
            type_id,
            genres_list: self.genres_list.iter().map(|g| g.id).collect(),
            container_id: self.container.as_ref().map(|c| c.id).unwrap_or_default(),
            container_position: self.position.unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeRequest {
    pub episode_number: i32,
    pub title: String,
    pub description: String,
    pub cover: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonRequest {
    pub season_number: i32,
    pub coming_soon: bool,
    pub episodes_list: Vec<EpisodeRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertEpisodesResponse {
    pub id: String,
    #[serde(default)]
    pub seasons_list: Vec<SeasonLiteResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullProfileResponse {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadRequest {
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    pub success: bool,
    pub message: String,
    pub filename: String,
    pub local_path: String,
    pub remote_path: String,
    pub command_output: String,
}

/// Error body returned by the API (`ApiError{status,message}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    #[serde(default)]
    pub status: u16,
    #[serde(default)]
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_response_uses_content_field() {
        let raw = r#"{"content":[{"id":1,"message":"m","reportedAt":"2026-01-01T00:00:00Z","userId":2,"userEmail":"a@b.c","statusId":1,"statusName":"Solicitado","tmdbId":3,"contentTypeName":"Película","rejectionReason":null}],"totalPages":2,"totalElements":21,"number":0}"#;
        let page: PageResponse<SuggestedContentReportResponse> = serde_json::from_str(raw).unwrap();
        assert_eq!(page.content.len(), 1);
        assert_eq!(page.content[0].tmdb_id, 3);
        assert_eq!(page.total_pages, 2);
    }

    #[test]
    fn content_response_round_trips_to_request() {
        let raw = r#"{"id":"movie","tmdbId":10,"title":"T","year":2020,"description":"d","rating":7.5,"age":13,"cover":"c","background":"b","trailer":"t","trailerDuration":90,"comingSoon":true,"type":"Película","container":{"id":4,"name":"c"},"position":2,"genresList":[{"id":5,"name":"g"}],"seasonsList":[]}"#;
        let content: ContentResponse = serde_json::from_str(raw).unwrap();
        let request = content.to_request(false);
        assert_eq!(request.type_id, 1);
        assert_eq!(request.container_id, 4);
        assert_eq!(request.genres_list, vec![5]);
        assert!(!request.coming_soon);
    }
}
