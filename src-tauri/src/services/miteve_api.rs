//! HTTP client for miteve-api. The webview never talks HTTP directly (CORS
//! does not allow the Tauri origin), so every call goes through these
//! commands. The configured base URL is the API root, e.g.
//! `https://host/new-api`.

use reqwest::{RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;

use super::{
    auth,
    config::AppConfig,
    error::AppError,
    models::{
        ApiErrorBody, ContainerResponse, ContentRequest, ContentResponse, FullProfileResponse,
        GenreResponse, InsertEpisodesResponse, LoginRequest, PageResponse, SeasonRequest,
        SuggestedContentReportResponse, UpdateSuggestedContentReportStatusRequest, UploadRequest,
        UploadResponse,
    },
};

pub struct ApiClient {
    http: reqwest::Client,
    base_url: String,
    token: Option<String>,
}

impl ApiClient {
    /// Client without a session (login only).
    pub fn new(config: &AppConfig) -> Result<Self, AppError> {
        let base_url = config
            .api_base_url
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .ok_or_else(|| AppError::Config("API base URL is not configured".into()))?
            .trim_end_matches('/')
            .to_string();
        Ok(Self {
            http: reqwest::Client::new(),
            base_url,
            token: None,
        })
    }

    /// Client carrying the stored JWT.
    pub fn with_session(config: &AppConfig) -> Result<Self, AppError> {
        let mut client = Self::new(config)?;
        client.token = Some(
            auth::load_token()?.ok_or_else(|| AppError::Auth("no active session".into()))?,
        );
        Ok(client)
    }

    fn request(&self, method: reqwest::Method, path: &str) -> RequestBuilder {
        let builder = self.http.request(method, format!("{}{}", self.base_url, path));
        match &self.token {
            Some(token) => builder.bearer_auth(token),
            None => builder,
        }
    }

    async fn handle<T: DeserializeOwned>(&self, response: Response) -> Result<T, AppError> {
        let response = self.check_status(response).await?;
        let text = response.text().await.map_err(network_error)?;
        serde_json::from_str(&text)
            .map_err(|e| AppError::Network(format!("invalid API response: {e}")))
    }

    async fn handle_optional<T: DeserializeOwned>(
        &self,
        response: Response,
    ) -> Result<Option<T>, AppError> {
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        self.handle(response).await.map(Some)
    }

    async fn handle_empty(&self, response: Response) -> Result<(), AppError> {
        self.check_status(response).await.map(|_| ())
    }

    async fn check_status(&self, response: Response) -> Result<Response, AppError> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let body = response.text().await.unwrap_or_default();
        let message = serde_json::from_str::<ApiErrorBody>(&body)
            .ok()
            .map(|error| error.message)
            .filter(|message| !message.is_empty())
            .unwrap_or(body);
        Err(match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                let _ = auth::clear_token();
                AppError::Auth(message)
            }
            StatusCode::NOT_FOUND => AppError::NotFound(message),
            StatusCode::CONFLICT => AppError::Conflict(message),
            StatusCode::SERVICE_UNAVAILABLE => AppError::Unavailable(message),
            other => AppError::Network(format!("HTTP {other}: {message}")),
        })
    }

    /// Login returns the JWT in the `Authorization` response header.
    pub async fn login(&self, email: &str, password: &str) -> Result<String, AppError> {
        let response = self
            .request(reqwest::Method::POST, "/login")
            .json(&LoginRequest {
                email: email.to_string(),
                password: password.to_string(),
            })
            .send()
            .await
            .map_err(network_error)?;
        let response = self.check_status(response).await?;
        response
            .headers()
            .get(reqwest::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.trim_start_matches("Bearer ").to_string())
            .filter(|token| !token.is_empty())
            .ok_or_else(|| AppError::Auth("login response has no token".into()))
    }

    pub async fn get_suggestions(
        &self,
        page: u32,
        size: u32,
    ) -> Result<PageResponse<SuggestedContentReportResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, "/suggested-content-reports")
            .query(&[("page", page), ("size", size)])
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn get_rejected_suggestions(
        &self,
        page: u32,
        size: u32,
    ) -> Result<PageResponse<SuggestedContentReportResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, "/suggested-content-reports/rejected")
            .query(&[("page", page), ("size", size)])
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn get_suggestion(&self, id: i64) -> Result<SuggestedContentReportResponse, AppError> {
        let response = self
            .request(
                reqwest::Method::GET,
                &format!("/suggested-content-reports/{id}"),
            )
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn suggestion_exists(
        &self,
        tmdb_id: i64,
        content_type_id: i64,
    ) -> Result<bool, AppError> {
        let response = self
            .request(
                reqwest::Method::GET,
                &format!("/suggested-content-reports/exists/{tmdb_id}/{content_type_id}"),
            )
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn update_suggestion_status(
        &self,
        id: i64,
        status_id: i64,
        rejection_reason: Option<String>,
    ) -> Result<(), AppError> {
        let response = self
            .request(
                reqwest::Method::PATCH,
                &format!("/suggested-content-reports/{id}/status"),
            )
            .json(&UpdateSuggestedContentReportStatusRequest {
                status_id,
                rejection_reason,
            })
            .send()
            .await
            .map_err(network_error)?;
        self.handle_empty(response).await
    }

    pub async fn get_content_by_tmdb(
        &self,
        tmdb_id: i64,
    ) -> Result<Option<ContentResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, &format!("/contents/tmdb/{tmdb_id}"))
            .send()
            .await
            .map_err(network_error)?;
        self.handle_optional(response).await
    }

    pub async fn get_content(&self, id: &str) -> Result<ContentResponse, AppError> {
        let response = self
            .request(reqwest::Method::GET, &format!("/contents/{id}"))
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn search_contents(
        &self,
        title: &str,
        page: u32,
        size: u32,
    ) -> Result<PageResponse<ContentResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, "/contents/search")
            .query(&[
                ("title", title.to_string()),
                ("page", page.to_string()),
                ("size", size.to_string()),
            ])
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn like_content(&self, title: &str) -> Result<Option<ContentResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, &format!("/contents/like/{title}"))
            .send()
            .await
            .map_err(network_error)?;
        self.handle_optional(response).await
    }

    pub async fn get_containers(&self) -> Result<Vec<ContainerResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, "/containers")
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn get_genres(&self) -> Result<Vec<GenreResponse>, AppError> {
        let response = self
            .request(reqwest::Method::GET, "/genres")
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn get_profile_main(&self, user_id: &str) -> Result<FullProfileResponse, AppError> {
        let response = self
            .request(
                reqwest::Method::GET,
                &format!("/profiles/user/{user_id}/main"),
            )
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn create_content(
        &self,
        request: &ContentRequest,
    ) -> Result<ContentResponse, AppError> {
        let response = self
            .request(reqwest::Method::POST, "/contents")
            .json(request)
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn update_content(
        &self,
        id: &str,
        request: &ContentRequest,
    ) -> Result<ContentResponse, AppError> {
        let response = self
            .request(reqwest::Method::PUT, &format!("/contents/{id}"))
            .json(request)
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn add_seasons(
        &self,
        content_id: &str,
        request: &SeasonRequest,
    ) -> Result<InsertEpisodesResponse, AppError> {
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("/contents/{content_id}/seasons"),
            )
            .json(request)
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn upload_to_server(&self, filename: &str) -> Result<UploadResponse, AppError> {
        let response = self
            .request(reqwest::Method::POST, "/upload/to-server")
            .json(&UploadRequest {
                filename: filename.to_string(),
            })
            .send()
            .await
            .map_err(network_error)?;
        self.handle(response).await
    }

    pub async fn verify_dash(
        &self,
        slug: &str,
        content_type: &str,
        tmdb_id: i64,
    ) -> Result<String, AppError> {
        let response = self
            .request(reqwest::Method::GET, "/upload/verify-dash")
            .query(&[
                ("slug", slug.to_string()),
                ("type", content_type.to_string()),
                ("tmdbId", tmdb_id.to_string()),
            ])
            .send()
            .await
            .map_err(network_error)?;
        let response = self.check_status(response).await?;
        response.text().await.map_err(network_error)
    }
}

fn network_error(error: reqwest::Error) -> AppError {
    AppError::Network(error.to_string())
}
