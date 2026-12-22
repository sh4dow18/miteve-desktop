//! Direct TMDB metadata access (the API key never leaves the Rust core).
//! Results are cached in memory per session to keep list scrolling cheap.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use super::{config::AppConfig, error::AppError};

const TMDB_API: &str = "https://api.themoviedb.org/3";
const IMAGE_BASE: &str = "https://image.tmdb.org/t/p";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TmdbDetails {
    pub title: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub year: Option<String>,
    pub rating: f64,
    pub overview: String,
    pub tagline: Option<String>,
    pub genres: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct TmdbGenre {
    name: String,
}

#[derive(Debug, Deserialize)]
struct TmdbRaw {
    title: Option<String>,
    name: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    vote_average: Option<f64>,
    overview: Option<String>,
    tagline: Option<String>,
    genres: Option<Vec<TmdbGenre>>,
}

pub fn is_series(content_type: &str) -> bool {
    let normalized = content_type.to_lowercase();
    normalized.contains("serie") || normalized.contains("tv") || normalized.contains("show")
}

fn cache() -> &'static Mutex<HashMap<String, TmdbDetails>> {
    static CACHE: OnceLock<Mutex<HashMap<String, TmdbDetails>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub async fn fetch_details(
    config: &AppConfig,
    tmdb_id: i64,
    content_type: &str,
) -> Result<TmdbDetails, AppError> {
    let key = config
        .tmdb_api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| AppError::Config("TMDB API key is not configured".into()))?;

    let kind = if is_series(content_type) { "tv" } else { "movie" };
    let cache_key = format!("{kind}/{tmdb_id}");
    if let Some(hit) = cache().lock().ok().and_then(|c| c.get(&cache_key).cloned()) {
        return Ok(hit);
    }

    let response = reqwest::Client::new()
        .get(format!("{TMDB_API}/{kind}/{tmdb_id}"))
        .query(&[("api_key", key), ("language", "es-MX")])
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("TMDB HTTP {}", response.status())));
    }
    let raw: TmdbRaw = response
        .json()
        .await
        .map_err(|e| AppError::Network(format!("invalid TMDB response: {e}")))?;

    let details = TmdbDetails {
        title: raw
            .title
            .or(raw.name)
            .unwrap_or_else(|| format!("TMDB #{tmdb_id}")),
        poster_url: raw.poster_path.map(|path| format!("{IMAGE_BASE}/w342{path}")),
        backdrop_url: raw.backdrop_path.map(|path| format!("{IMAGE_BASE}/original{path}")),
        year: raw
            .release_date
            .or(raw.first_air_date)
            .filter(|date| date.len() >= 4)
            .map(|date| date[..4].to_string()),
        rating: raw.vote_average.unwrap_or_default(),
        overview: raw.overview.unwrap_or_default(),
        tagline: raw.tagline.filter(|tagline| !tagline.is_empty()),
        genres: raw
            .genres
            .unwrap_or_default()
            .into_iter()
            .map(|genre| genre.name)
            .collect(),
    };

    if let Ok(mut cache) = cache().lock() {
        cache.insert(cache_key, details.clone());
    }
    Ok(details)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TmdbEpisode {
    pub title: String,
    pub overview: String,
    pub still_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TmdbSeasonRaw {
    episodes: Option<Vec<TmdbEpisodeRaw>>,
}

#[derive(Debug, Deserialize)]
struct TmdbEpisodeRaw {
    episode_number: Option<u32>,
    name: Option<String>,
    overview: Option<String>,
    still_path: Option<String>,
}

/// Episode metadata (title, overview, still) from a TV season, used when
/// registering episodes in the API.
pub async fn fetch_episode(
    config: &AppConfig,
    tmdb_id: i64,
    season: u32,
    episode: u32,
) -> Result<Option<TmdbEpisode>, AppError> {
    let key = config
        .tmdb_api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| AppError::Config("TMDB API key is not configured".into()))?;

    let response = reqwest::Client::new()
        .get(format!("{TMDB_API}/tv/{tmdb_id}/season/{season}"))
        .query(&[("api_key", key), ("language", "es-MX")])
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("TMDB HTTP {}", response.status())));
    }
    let raw: TmdbSeasonRaw = response
        .json()
        .await
        .map_err(|e| AppError::Network(format!("invalid TMDB response: {e}")))?;

    Ok(raw
        .episodes
        .unwrap_or_default()
        .into_iter()
        .find(|item| item.episode_number == Some(episode))
        .map(|item| TmdbEpisode {
            title: item.name.unwrap_or_default(),
            overview: item.overview.unwrap_or_default(),
            still_url: item.still_path.map(|path| format!("{IMAGE_BASE}/w300{path}")),
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_series_names() {
        assert!(is_series("Serie"));
        assert!(is_series("TV"));
        assert!(!is_series("Película"));
        assert!(!is_series("movie"));
    }
}
