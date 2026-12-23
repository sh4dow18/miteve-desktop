//! Source discovery for the local retrieval pipeline. Ports miteve-api's
//! LamovieScrapeService: WordPress search on both mirrors, browser-grade
//! headers, Cloudflare detection with a curl fallback, pause-banner check,
//! best-post scoring, episode lookup on the owning mirror, player downloads
//! and Mediafire direct-link resolution.

use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use reqwest::header::HeaderValue;
use serde::Deserialize;
use serde_json::Value;

use super::{anime_fallback, error::AppError, tmdb::is_series};

pub const LAMOVIE_ORG: &str = "https://lamovie.org";
pub const LAMOVIE_LA: &str = "https://lamovie.la";
pub const LAMOVIE_FAST_API: &str = "https://lamovie.org/wp-api/v1";
pub const LAMOVIE_LA_FAST_API: &str = "https://lamovie.la/wp-api/v1";

pub const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";
const BROWSER_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8";
const BROWSER_LANG: &str = "es-ES,es;q=0.9,en;q=0.8";

const PAUSE_MARKERS: [&str; 5] = [
    "descargas del sitio están pausadas",
    "descargas pausadas",
    "problema puntual en el servidor",
    "pico de tráfico",
    "incidencia en el centro de datos",
];

#[derive(Debug, Clone)]
pub struct ScrapeInput {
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
    #[serde(default)]
    pub all_downloads: Vec<DownloadEntry>,
    #[serde(default)]
    pub fallback_reason: Option<String>,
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
    /// Mirror that returned the post; ids are not interchangeable between hosts.
    #[serde(skip)]
    pub source_api: String,
}

#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
pub struct DownloadEntry {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub url_raw: String,
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub quality: String,
    /// The API sends either a string or a number here; keep it opaque.
    #[serde(default)]
    pub size: Option<serde_json::Value>,
}

pub fn http() -> reqwest::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(reqwest::header::USER_AGENT, HeaderValue::from_static(BROWSER_UA));
    headers.insert(reqwest::header::ACCEPT_LANGUAGE, HeaderValue::from_static(BROWSER_LANG));
    headers.insert("Upgrade-Insecure-Requests", HeaderValue::from_static("1"));
    headers.insert("Sec-Fetch-Dest", HeaderValue::from_static("document"));
    headers.insert("Sec-Fetch-Mode", HeaderValue::from_static("navigate"));
    headers.insert("Sec-Fetch-Site", HeaderValue::from_static("none"));
    headers.insert(reqwest::header::REFERER, HeaderValue::from_static("https://www.google.com/"));
    reqwest::Client::builder()
        .default_headers(headers)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .unwrap_or_default()
}

/// Same cleanup as the API: trim, drop control chars, strip surrounding
/// quotes/brackets, trailing punctuation, and encode spaces.
pub fn clean_url(raw: &str) -> String {
    let trimmed = raw.trim();
    let trimmed = trimmed.trim_matches(|c: char| matches!(c, '"' | '\'' | '<' | '>' | '(' | ')' | '[' | ']'));
    let trimmed = trimmed.trim_end_matches(|c: char| matches!(c, '.' | ',' | ';' | '!' | ')'));
    let cleaned: String = trimmed
        .chars()
        .filter(|c| !matches!(c, '\r' | '\n' | '\t') && !c.is_control())
        .collect();
    cleaned.replace(' ', "%20")
}

pub fn is_cloudflare_challenge(body: &str) -> bool {
    body.contains("<title>Just a moment")
        || body.contains("Checking if the site connection is secure")
        || (body.contains("cf-mitigated") && body.contains("cloudflare") && body.len() < 20_000)
}

fn curl_get(url: &str) -> Result<String, AppError> {
    let accept = format!("Accept: {BROWSER_ACCEPT}");
    let language = format!("Accept-Language: {BROWSER_LANG}");
    let output = Command::new("curl")
        .args([
            "-s", "-L", "--http2", "--compressed",
            "-A", BROWSER_UA,
            "-H", &accept,
            "-H", &language,
            "-H", "Upgrade-Insecure-Requests: 1",
            "-H", "Sec-Fetch-Dest: document",
            "-H", "Sec-Fetch-Mode: navigate",
            "-H", "Sec-Fetch-Site: none",
            "-H", "Referer: https://www.google.com/",
            "--max-time", "25",
            url,
        ])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| AppError::Unavailable(format!("curl no disponible: {e}")))?;
    if !output.status.success() {
        return Err(AppError::Unavailable(format!("curl falló para {url}")));
    }
    let body = String::from_utf8_lossy(&output.stdout).to_string();
    if body.trim().is_empty() {
        return Err(AppError::Unavailable(format!("curl devolvió vacío para {url}")));
    }
    if is_cloudflare_challenge(&body) {
        return Err(AppError::Unavailable(format!("Cloudflare bloqueó {url} incluso con curl")));
    }
    Ok(body)
}

/// GET with the browser header set: 2xx body (Cloudflare challenge → curl
/// fallback), 404 → NotFound, 403/429/5xx-like → curl fallback.
pub async fn http_get(client: &reqwest::Client, url: &str, accept: &str) -> Result<String, AppError> {
    let response = client
        .get(url)
        .header(reqwest::header::ACCEPT, accept)
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    let status = response.status();
    if status.is_success() {
        let body = response
            .text()
            .await
            .map_err(|e| AppError::Network(e.to_string()))?;
        if is_cloudflare_challenge(&body) {
            return curl_get(url);
        }
        return Ok(body);
    }
    if status.as_u16() == 404 {
        return Err(AppError::NotFound(format!("{url} (HTTP 404)")));
    }
    match status.as_u16() {
        403 | 429 | 503 | 520 | 521 | 522 | 523 | 524 => curl_get(url),
        code => Err(AppError::Unavailable(format!("Error HTTP {code} en {url}"))),
    }
}

/// The mirrors sometimes pause downloads; cached for 90 s like the API.
pub async fn downloads_paused(client: &reqwest::Client) -> bool {
    type Cache = Mutex<Option<(Instant, bool)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Some((checked_at, paused)) = cache.lock().ok().and_then(|c| *c) {
        if checked_at.elapsed() < Duration::from_secs(90) {
            return paused;
        }
    }
    let mut paused = false;
    for host in [LAMOVIE_ORG, LAMOVIE_LA] {
        let body = match client
            .get(host)
            .header(reqwest::header::ACCEPT, "text/html")
            .header(reqwest::header::USER_AGENT, "Mozilla/5.0")
            .send()
            .await
        {
            Ok(response) => response.text().await.unwrap_or_default(),
            Err(_) => String::new(),
        }
        .to_lowercase();
        if PAUSE_MARKERS.iter().any(|marker| body.contains(marker)) {
            paused = true;
            break;
        }
    }
    if let Ok(mut slot) = cache.lock() {
        *slot = Some((Instant::now(), paused));
    }
    paused
}

pub fn lamovie_is_series(kind: &str) -> bool {
    let normalized = kind.to_lowercase();
    matches!(
        normalized.as_str(),
        "tvshows" | "series" | "tv" | "animes" | "anime"
    ) || normalized.contains("serie")
}

fn allowed_types(want_series: bool) -> &'static [&'static str] {
    if want_series {
        &["tvshows", "tvshow", "tv", "series", "serie", "animes", "anime"]
    } else {
        &["movies", "movie", "pelicula", "peliculas", "animes", "anime"]
    }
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
    let allowed = allowed_types(want_series);
    let mut best = None;
    let mut best_score: i32 = -1;
    for post in posts {
        if !allowed.contains(&post.kind.to_lowercase().as_str()) {
            continue;
        }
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

pub fn is_latino_lang(lang: &str) -> bool {
    let lang = lang.to_lowercase();
    ["latino", "latin", "latín", "dobl"].iter().any(|tag| lang.contains(tag))
}

/// Mediafire first (latino when available), then latino entries, then
/// mediafire > mega > torrent > other. Torrent is only a fallback.
pub fn pick_entry(entries: &[DownloadEntry]) -> Option<&DownloadEntry> {
    let mediafire: Vec<&DownloadEntry> = entries
        .iter()
        .filter(|entry| entry_priority(entry) == 0)
        .collect();
    if !mediafire.is_empty() {
        return mediafire
            .iter()
            .find(|entry| is_latino_lang(&entry.lang))
            .copied()
            .or_else(|| mediafire.first().copied());
    }
    let latino: Vec<&DownloadEntry> = entries
        .iter()
        .filter(|entry| is_latino_lang(&entry.lang))
        .collect();
    let pool: Vec<&DownloadEntry> = if latino.is_empty() {
        entries.iter().collect()
    } else {
        latino
    };
    pool.into_iter().min_by_key(|entry| entry_priority(entry))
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
        .header(reqwest::header::ACCEPT, "application/json")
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
        .filter_map(|post| serde_json::from_value::<LamoviePost>(post).ok())
        .map(|mut post| {
            post.source_api = fast_api.to_string();
            post
        })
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
        .header(reqwest::header::ACCEPT, "application/json")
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
        .header(reqwest::header::ACCEPT, "application/json")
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

/// Resolve a Mediafire share page to its direct download link.
pub async fn resolve_mediafire(
    client: &reqwest::Client,
    page_url: &str,
    cookie: Option<&str>,
) -> Result<String, AppError> {
    let url = clean_url(page_url);
    if !url.to_lowercase().contains("mediafire.com") {
        return Err(AppError::Config("URL no es de mediafire".into()));
    }
    let body = match cookie {
        Some(cookie) => http_get_with_cookie(client, &url, BROWSER_ACCEPT, cookie).await?,
        None => match http_get(client, &url, BROWSER_ACCEPT).await {
            Ok(body) => body,
            // Mediafire answers 403 via Cloudflare: keep the word in the error
            // so the pipeline can offer the verification webview.
            Err(error) => {
                return Err(AppError::Unavailable(format!(
                    "Mediafire no respondió (posible Cloudflare): {error}"
                )))
            }
        },
    };
    let direct = extract_mediafire_direct(&body)
        .ok_or_else(|| AppError::NotFound(format!("Mediafire direct link in {url}")))?;
    Ok(clean_url(&direct.replace("&amp;", "&")))
}

/// Re-resolves a Mediafire page with a Cloudflare clearance cookie obtained
/// from the verification webview.
pub async fn resolve_mediafire_with_cookie(page_url: &str, cookie: &str) -> Result<String, AppError> {
    let client = http();
    resolve_mediafire(&client, page_url, Some(cookie)).await
}

/// GET with the browser header set plus an explicit Cookie header; used to
/// retry Mediafire after the webview solved the Cloudflare challenge.
async fn http_get_with_cookie(
    client: &reqwest::Client,
    url: &str,
    accept: &str,
    cookie: &str,
) -> Result<String, AppError> {
    let response = client
        .get(url)
        .header(reqwest::header::ACCEPT, accept)
        .header(reqwest::header::COOKIE, cookie)
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if status.is_success() && !is_cloudflare_challenge(&body) {
        return Ok(body);
    }
    Err(AppError::Unavailable(format!(
        "Mediafire HTTP {status} con cookie de verificación"
    )))
}

/// Full discovery for one report: lamovie (org, then la) is the only provider
/// wired for now; the result carries the provider name for future chains.
pub async fn find_source(
    _config: &super::config::AppConfig,
    input: &ScrapeInput,
) -> Result<ScrapeResult, AppError> {
    let client = http();
    let want_series = is_series(&input.content_type);

    if downloads_paused(&client).await {
        return Err(AppError::Unavailable(
            "las descargas de lamovie están pausadas temporalmente".into(),
        ));
    }

    let mut attempts: Vec<String> = Vec::new();
    let mut posts: Vec<LamoviePost> = Vec::new();
    for (fast_api, label) in [(LAMOVIE_FAST_API, "lamovie"), (LAMOVIE_LA_FAST_API, "lamovie.la")] {
        match search_lamovie(&client, fast_api, &input.title).await {
            Ok(found) => {
                attempts.push(format!("{label}: {} resultado(s)", found.len()));
                posts.extend(found);
            }
            Err(error) => attempts.push(format!("{label}: error - {error}")),
        }
        if posts.len() >= 10 {
            break;
        }
    }

    let picked = pick_best_post(&posts, &input.title, input.year.as_deref(), want_series);
    let post = match picked {
        Some(post) => post.clone(),
        None => {
            // Anime coverage gap: lamovie has nothing, try the anime chain.
            if want_series {
                if let (Some(season), Some(episode)) = (input.season, input.episode) {
                    let anime_input = anime_fallback::AnimeInput {
                        title: &input.title,
                        season,
                        episode,
                    };
                    if let Some(source) = anime_fallback::find_anime_source(&anime_input).await? {
                        let download_url = anime_fallback::resolve_source(&source).await?;
                        return Ok(ScrapeResult {
                            provider: source.provider,
                            page_url: source.page_url,
                            download_url,
                            all_downloads: Vec::new(),
                            fallback_reason: None,
                        });
                    }
                }
            }
            return Err(AppError::NotFound(format!(
                "no source found for '{}' ({})",
                input.title,
                attempts.join("; ")
            )));
        }
    };

    let fast_api = post.source_api.clone();
    let post_id = if lamovie_is_series(&post.kind) {
        let (season, episode) = match (input.season, input.episode) {
            (Some(season), Some(episode)) => (season, episode),
            _ => return Err(AppError::Config("season and episode are required for series".into())),
        };
        find_episode_post(&client, &fast_api, post.id, season, episode)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("episode S{season}E{episode} not found for '{}'", input.title))
            })?
    } else {
        post.id
    };

    let entries = fetch_player(&client, &fast_api, post_id).await?;
    let entry = pick_entry(&entries)
        .ok_or_else(|| AppError::NotFound("the player returned no download links".into()))?;
    let raw = if entry.url_raw.is_empty() { entry.url.clone() } else { entry.url_raw.clone() };

    let mut fallback_reason = None;
    let download_url = if raw.to_lowercase().contains("mediafire.com") {
        // Try every Mediafire entry: each mirror file can be dead (404) or
        // blocked independently.
        let mediafire_urls: Vec<String> = entries
            .iter()
            .filter_map(|entry| {
                let url = if entry.url_raw.is_empty() { entry.url.clone() } else { entry.url_raw.clone() };
                if url.to_lowercase().contains("mediafire.com") { Some(url) } else { None }
            })
            .collect();
        let mut resolved = None;
        let mut last_error = None;
        for page in &mediafire_urls {
            match resolve_mediafire(&client, page, None).await {
                Ok(direct) => {
                    resolved = Some(direct);
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        match resolved {
            Some(direct) => direct,
            None => {
                let error = last_error.expect("at least one mediafire url was tried");
                match torrent_candidate(&entries) {
                    Some(torrent) => {
                        fallback_reason = Some(error.to_string());
                        torrent
                    }
                    None => {
                        return Err(AppError::Unavailable(format!(
                            "{error}; no torrent entry available either"
                        )))
                    }
                }
            }
        }
    } else if raw.starts_with("magnet:") || raw.ends_with(".torrent") {
        // The download step can still use the torrent through aria2c.
        raw.clone()
    } else {
        raw.clone()
    };

    Ok(ScrapeResult {
        provider: if fast_api.contains(".la") { "lamovie.la".into() } else { "lamovie".into() },
        page_url: raw,
        download_url,
        all_downloads: entries,
        fallback_reason,
    })
}

/// Torrent fallback candidate, tiered like a preference list: 1080p latino
/// first, then any 1080p, then latino, then any torrent; `.torrent` URL
/// preferred over a magnet link (same preference as the API).
pub fn torrent_candidate(entries: &[DownloadEntry]) -> Option<String> {
    let mut candidates: Vec<(u8, &DownloadEntry)> = entries
        .iter()
        .filter_map(|entry| {
            let url = if entry.url_raw.is_empty() { &entry.url } else { &entry.url_raw };
            if !(url.starts_with("magnet:") || url.to_lowercase().contains(".torrent")) {
                return None;
            }
            let hd = entry.quality.to_lowercase().contains("1080p");
            let latino = is_latino_lang(&entry.lang);
            let rank = match (hd, latino) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => 2,
                (false, false) => 3,
            };
            let torrent_file = if url.to_lowercase().contains(".torrent") { 0 } else { 1 };
            Some((rank * 2 + torrent_file, entry))
        })
        .collect();
    candidates.sort_by_key(|(score, _)| *score);
    candidates.first().map(|(_, entry)| {
        if entry.url_raw.is_empty() { entry.url.clone() } else { entry.url_raw.clone() }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "network probe: run with --ignored --nocapture"]
    async fn probe_dragon_ball_mediafire() {
        let config = crate::services::config::AppConfig {
            api_base_url: None,
            tmdb_api_key: None,
            ssh_host: None,
            ssh_port: None,
            ssh_user: None,
            remote_root: None,
            ssh_password: None,
        };
        let input = ScrapeInput {
            title: "Dragon Ball Super: Super Hero".into(),
            year: Some("2022".into()),
            content_type: "Película".into(),
            season: None,
            episode: None,
        };
        let source = find_source(&config, &input).await.expect("scrape");
        println!("source: {} -> {}", source.provider, source.download_url);
        let client = http();
        let posts = search_lamovie(&client, LAMOVIE_FAST_API, &input.title).await.expect("search");
        let post = pick_best_post(&posts, &input.title, input.year.as_deref(), false).expect("post");
        let entries = fetch_player(&client, &post.source_api, post.id).await.expect("player");
        for entry in &entries {
            let url = if entry.url_raw.is_empty() { &entry.url } else { &entry.url_raw };
            println!(
                "prio {} latino {} lang={:?} {}",
                entry_priority(entry),
                is_latino_lang(&entry.lang),
                entry.lang,
                url
            );
        }
        let chosen = pick_entry(&entries).expect("entry");
        let chosen_url = if chosen.url_raw.is_empty() { &chosen.url } else { &chosen.url_raw };
        println!("chosen: {chosen_url}");
        if chosen_url.contains("mediafire.com") {
            println!("resolve: {:?}", resolve_mediafire(&client, chosen_url, None).await);
        }
    }

    fn post(id: i64, title: &str, year: &str, kind: &str) -> LamoviePost {
        LamoviePost {
            id,
            title: title.into(),
            original_title: String::new(),
            slug: title.to_lowercase().replace(' ', "-"),
            release_date: format!("{year}-01-01"),
            kind: kind.into(),
            source_api: LAMOVIE_FAST_API.into(),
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
            DownloadEntry { url: "https://mega.nz/file/x".into(), ..Default::default() },
            DownloadEntry { url: "https://www.mediafire.com/file/x".into(), ..Default::default() },
            DownloadEntry { url: "magnet:?xt=urn:btih:x".into(), ..Default::default() },
        ];
        assert_eq!(pick_entry(&entries).unwrap().url, "https://www.mediafire.com/file/x");
    }

    #[test]
    fn prefers_latino_entries() {
        let entries = vec![
            DownloadEntry { url: "https://www.mediafire.com/file/jp".into(), lang: "Japonés".into(), ..Default::default() },
            DownloadEntry { url: "https://www.mediafire.com/file/es".into(), lang: "Latino".into(), ..Default::default() },
        ];
        assert_eq!(pick_entry(&entries).unwrap().url, "https://www.mediafire.com/file/es");
    }

    #[test]
    fn never_prefers_torrent_over_mediafire() {
        let entries = vec![
            DownloadEntry {
                url: "magnet:?xt=urn:btih:x".into(),
                lang: "Latino".into(),
                ..Default::default()
            },
            DownloadEntry {
                url: "https://www.mediafire.com/file/jp".into(),
                lang: "Japonés".into(),
                ..Default::default()
            },
        ];
        assert_eq!(pick_entry(&entries).unwrap().url, "https://www.mediafire.com/file/jp");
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

    #[test]
    fn cleans_urls_like_the_api() {
        assert_eq!(clean_url(" https://x.com/a b\r\n"), "https://x.com/a%20b");
        assert_eq!(clean_url("(https://x.com/f)."), "https://x.com/f");
    }

    #[test]
    fn detects_cloudflare_challenges() {
        assert!(is_cloudflare_challenge("<title>Just a moment...</title>"));
        assert!(is_cloudflare_challenge("Checking if the site connection is secure"));
        assert!(!is_cloudflare_challenge("<html>ok</html>"));
    }
}
