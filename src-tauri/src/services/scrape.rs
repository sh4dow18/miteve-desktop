//! Source discovery for the local retrieval pipeline. Ports the essential
//! lamovie flow from miteve-api's LamovieScrapeService: WordPress search on
//! both mirrors, best-post scoring, episode lookup, player downloads, and
//! Mediafire direct-link resolution.

use serde::Deserialize;
use serde_json::Value;

use super::{error::AppError, tmdb::is_series};

pub const LAMOVIE_FAST_API: &str = "https://lamovie.org/wp-api/v1";
pub const LAMOVIE_LA_FAST_API: &str = "https://lamovie.la/wp-api/v1";

const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone)]
pub struct ScrapeInput {
    pub tmdb_id: i64,
    pub title: String,
    pub year: Option<String>,
    /// Content type name from the API ("Serie", "Película", ...).
    pub content_type: String,
    pub season: Option<u32>,
    pub episode: Option<u32>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScrapeResult {
    pub provider: String,
    pub page_url: String,
    pub download_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LamoviePost {
    #[serde(rename = "_id")]
    pub id: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub original_title: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub release_date: String,
    #[serde(rename = "type", default)]
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DownloadEntry {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub url_raw: String,
}

fn http() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(BROWSER_UA)
        .build()
        .unwrap_or_default()
}

pub fn lamovie_is_series(kind: &str) -> bool {
    let normalized = kind.to_lowercase();
    normalized.contains("serie") || normalized.contains("tv") || normalized.contains("anime")
}

pub fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

pub fn pick_best_post<'a>(
    posts: &'a [LamoviePost],
    tmdb_title: &str,
    tmdb_year: Option<&str>,
    want_series: bool,
) -> Option<&'a LamoviePost> {
    let norm_title = normalize(tmdb_title);
    let mut best = None;
    let mut best_score: i32 = -1;
    for post in posts {
        let title = normalize(&post.title);
        let original = normalize(&post.original_title);
        let slug = normalize(&post.slug);

        let mut title_score = 0;
        if !title.is_empty() && (title.contains(&norm_title) || norm_title.contains(&title)) {
            title_score += 10;
        }
        if !original.is_empty() && (original.contains(&norm_title) || norm_title.contains(&original)) {
            title_score += 8;
        }
        if !slug.is_empty() && (slug.contains(&norm_title) || norm_title.contains(&slug)) {
            title_score += 5;
        }
        if title_score == 0 {
            continue;
        }

        let mut score = title_score;
        if let Some(year) = tmdb_year {
            if post.release_date.get(..4) == Some(year) {
                score += 10;
            }
        }
        if lamovie_is_series(&post.kind) == want_series {
            score += 5;
        }
        if score > best_score {
            best_score = score;
            best = Some(post);
        }
    }
    best
}

pub fn entry_priority(entry: &DownloadEntry) -> u8 {
    let url = if entry.url_raw.is_empty() { &entry.url } else { &entry.url_raw }.to_lowercase();
    if url.contains("mediafire.com") {
        0
    } else if url.contains("mega.nz") {
        1
    } else if url.starts_with("magnet:") || url.contains(".torrent") {
        2
    } else {
        3
    }
}

pub fn best_entry(entries: &[DownloadEntry]) -> Option<&DownloadEntry> {
    entries.iter().min_by_key(|entry| entry_priority(entry))
}

/// Mediafire serves an HTML page with the real file link; these are the same
/// four patterns used by miteve-api, in the same order.
pub fn extract_mediafire_direct(body: &str) -> Option<String> {
    let patterns = [
        r#"aria-label="Download file"[^>]*href="([^"]+)""#,
        r#"id="downloadButton"[^>]*href="([^"]+)""#,
        r#"href="(https://download[^"]+mediafire[^"]+)""#,
        r#"href="(https://download[^"]+)""#,
    ];
    for pattern in patterns {
        let regex = regex::Regex::new(pattern).ok()?;
        if let Some(capture) = regex.captures(body) {
            if let Some(url) = capture.get(1) {
                return Some(url.as_str().to_string());
            }
        }
    }
    None
}

pub async fn search_lamovie(
    client: &reqwest::Client,
    fast_api: &str,
    title: &str,
) -> Result<Vec<LamoviePost>, AppError> {
    let response = client
        .get(format!("{fast_api}/search"))
        .query(&[
            ("filter", "[]"),
            ("postType", "any"),
            ("q", title),
            ("postsPerPage", "10"),
        ])
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("lamovie search HTTP {}", response.status())));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|e| AppError::Network(format!("invalid lamovie response: {e}")))?;
    let posts = body
        .pointer("/data/posts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(posts
        .into_iter()
        .filter_map(|post| serde_json::from_value(post).ok())
        .collect())
}

pub async fn find_episode_post(
    client: &reqwest::Client,
    fast_api: &str,
    series_id: i64,
    season: u32,
    episode: u32,
) -> Result<Option<i64>, AppError> {
    let response = client
        .get(format!("{fast_api}/single/episodes/list"))
        .query(&[
            ("_id", series_id.to_string()),
            ("season", season.to_string()),
            ("page", "1".to_string()),
            ("postsPerPage", "50".to_string()),
        ])
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("lamovie episodes HTTP {}", response.status())));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|e| AppError::Network(format!("invalid lamovie response: {e}")))?;
    let posts = body
        .pointer("/data/posts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for post in posts {
        let post_season = post.get("season_number").and_then(Value::as_u64);
        let post_episode = post.get("episode_number").and_then(Value::as_u64);
        if post_season == Some(season as u64) && post_episode == Some(episode as u64) {
            return Ok(post.get("_id").and_then(Value::as_i64));
        }
    }
    Ok(None)
}

pub async fn fetch_player(
    client: &reqwest::Client,
    fast_api: &str,
    post_id: i64,
) -> Result<Vec<DownloadEntry>, AppError> {
    let response = client
        .get(format!("{fast_api}/player"))
        .query(&[("postId", post_id.to_string()), ("demo", "0".to_string())])
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("lamovie player HTTP {}", response.status())));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|e| AppError::Network(format!("invalid lamovie response: {e}")))?;
    let downloads = body
        .pointer("/data/downloads")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(downloads
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}

pub async fn resolve_mediafire(
    client: &reqwest::Client,
    page_url: &str,
) -> Result<String, AppError> {
    let response = client
        .get(page_url)
        .header("Referer", "https://www.google.com/")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("mediafire HTTP {}", response.status())));
    }
    let body = response
        .text()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    extract_mediafire_direct(&body)
        .ok_or_else(|| AppError::NotFound(format!("no direct Mediafire link in {page_url}")))
}

/// Full discovery for one report: lamovie (org, then la) is the only provider
/// wired for now; the result carries the provider name for future chains.
pub async fn find_source(
    _config: &super::config::AppConfig,
    input: &ScrapeInput,
) -> Result<ScrapeResult, AppError> {
    let client = http();
    let want_series = is_series(&input.content_type);

    let mut found: Option<(&str, LamoviePost)> = None;
    let mut last_error: Option<AppError> = None;
    for fast_api in [LAMOVIE_FAST_API, LAMOVIE_LA_FAST_API] {
        match search_lamovie(&client, fast_api, &input.title).await {
            Ok(posts) => {
                if let Some(post) = pick_best_post(&posts, &input.title, input.year.as_deref(), want_series) {
                    found = Some((fast_api, post.clone()));
                    break;
                }
            }
            Err(error) => last_error = Some(error),
        }
    }
    let (fast_api, post) = found.ok_or_else(|| {
        last_error.unwrap_or_else(|| AppError::NotFound(format!("no source found for '{}'", input.title)))
    })?;

    let post_id = if want_series {
        let (season, episode) = match (input.season, input.episode) {
            (Some(season), Some(episode)) => (season, episode),
            _ => return Err(AppError::Config("season and episode are required for series".into())),
        };
        find_episode_post(&client, fast_api, post.id, season, episode)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("episode S{season}E{episode} not found for '{}'", input.title)))?
    } else {
        post.id
    };

    let entries = fetch_player(&client, fast_api, post_id).await?;
    let entry = best_entry(&entries)
        .ok_or_else(|| AppError::NotFound("the player returned no download links".into()))?;
    let raw = if entry.url_raw.is_empty() { entry.url.clone() } else { entry.url_raw.clone() };

    let download_url = if raw.contains("mediafire.com") {
        resolve_mediafire(&client, &raw).await?
    } else if raw.starts_with("magnet:") || raw.ends_with(".torrent") {
        return Err(AppError::Unavailable(
            "torrent downloads are not supported by the desktop pipeline yet".into(),
        ));
    } else {
        raw.clone()
    };

    Ok(ScrapeResult {
        provider: if fast_api.contains(".la") { "lamovie.la".into() } else { "lamovie".into() },
        page_url: raw,
        download_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(id: i64, title: &str, year: &str, kind: &str) -> LamoviePost {
        LamoviePost {
            id,
            title: title.into(),
            original_title: String::new(),
            slug: title.to_lowercase().replace(' ', "-"),
            release_date: format!("{year}-01-01"),
            kind: kind.into(),
        }
    }

    #[test]
    fn normalizes_titles() {
        assert_eq!(normalize("Spider-Man: No Way Home"), "spidermannowayhome");
    }

    #[test]
    fn picks_matching_post_with_year_and_type() {
        let posts = vec![
            post(1, "Otra Pelicula", "2021", "movies"),
            post(2, "Dune", "2021", "movies"),
            post(3, "Dune", "1984", "movies"),
            post(4, "Dune", "2024", "series"),
        ];
        let best = pick_best_post(&posts, "Dune", Some("2021"), false).unwrap();
        assert_eq!(best.id, 2);
    }

    #[test]
    fn rejects_unrelated_posts() {
        let posts = vec![post(1, "Completely Different", "2020", "movies")];
        assert!(pick_best_post(&posts, "Dune", Some("2021"), false).is_none());
    }

    #[test]
    fn prioritizes_mediafire_entries() {
        let entries = vec![
            DownloadEntry { url: "https://mega.nz/file/x".into(), url_raw: String::new() },
            DownloadEntry { url: "https://www.mediafire.com/file/x".into(), url_raw: String::new() },
            DownloadEntry { url: "magnet:?xt=urn:btih:x".into(), url_raw: String::new() },
        ];
        assert_eq!(best_entry(&entries).unwrap().url, "https://www.mediafire.com/file/x");
    }

    #[test]
    fn extracts_mediafire_direct_link() {
        let html = r#"<a aria-label="Download file" class="btn" href="https://download123.mediafire.com/file/abc/movie.rar">Download</a>"#;
        assert_eq!(
            extract_mediafire_direct(html).as_deref(),
            Some("https://download123.mediafire.com/file/abc/movie.rar")
        );
        assert!(extract_mediafire_direct("<html>nothing</html>").is_none());
    }
}
