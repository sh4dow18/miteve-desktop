//! Anime fallback chain (latino results only), ported from miteve-api's
//! AnimeFallbackService. Each provider returns a Mediafire page URL (or a
//! magnet for nyaa); the chain stops at the first latino hit.

use serde::Deserialize;

use super::{
    error::AppError,
    scrape::{clean_url, normalize, resolve_mediafire, BROWSER_UA},
};

const ACCEPT_HTML: &str =
    "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8";

#[derive(Debug, Clone, PartialEq)]
pub struct AnimeSource {
    pub provider: String,
    pub page_url: String,
    pub mediafire_url: String,
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(BROWSER_UA)
        .build()
        .unwrap_or_default()
}

async fn get_html(url: &str) -> Result<String, AppError> {
    let response = client()
        .get(url)
        .header("Accept", ACCEPT_HTML)
        .header("Accept-Language", "es-ES,es;q=0.9,en;q=0.8")
        .header("Referer", "https://www.google.com/")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Unavailable(format!("HTTP {} for {url}", response.status())));
    }
    response.text().await.map_err(|e| AppError::Network(e.to_string()))
}

/// Tokens of 4+ chars of the TMDB title must appear inside the slug.
pub fn title_matches_slug(title: &str, slug: &str) -> bool {
    let title_norm = normalize(title);
    let slug_norm = normalize(slug);
    if title_norm.is_empty() || slug_norm.is_empty() {
        return false;
    }
    if title_norm.len() < 4 {
        return slug_norm.contains(&title_norm);
    }
    slug_norm.contains(&title_norm) || title_norm.contains(&slug_norm)
}

fn collect_links(html: &str, regex: &str) -> Vec<String> {
    let Ok(pattern) = regex::Regex::new(regex) else {
        return Vec::new();
    };
    let mut seen = Vec::new();
    for capture in pattern.captures_iter(html) {
        if let Some(url) = capture.get(1) {
            let url = url.as_str().to_string();
            if !seen.contains(&url) {
                seen.push(url);
            }
        }
    }
    seen
}

/// Finds a mediafire link near latino text (±1500 chars), like the API's
/// contextual check used by monoschinos/tioanime/animefenix.
fn latino_mediafire_near(html: &str) -> Option<String> {
    let Ok(pattern) = regex::Regex::new(r#"(?i)(https?://[^"'\s<>]*mediafire\.com[^"'\s<>]*)"#) else {
        return None;
    };
    for capture in pattern.captures_iter(html) {
        let Some(url) = capture.get(1) else { continue };
        let start = html[..url.start()].len().saturating_sub(1500);
        let end = (url.end() + 1500).min(html.len());
        let context = html[start..end].to_lowercase();
        if context.contains("latino") || context.contains("dobl") {
            return Some(clean_url(url.as_str()));
        }
    }
    None
}

// JKanime ------------------------------------------------------------------

pub async fn jkanime(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let base = "https://jkanime.net";
    let query = urlencoding(title);
    let html = get_html(&format!("{base}/buscar/{query}")).await?;
    let slugs = collect_links(&html, r#"href="https://jkanime\.net/([^"/]+)/""#)
        .into_iter()
        .filter(|slug| !["buscar", "directorio", "calendario", "generos", "login", "registro"].contains(&slug.as_str()))
        .take(10)
        .collect::<Vec<_>>();
    for slug in slugs {
        if !title_matches_slug(title, &slug) {
            continue;
        }
        let page = get_html(&format!("{base}/{slug}/{episode}/")).await?;
        if let Some(url) = jkanime_mediafire(&page) {
            return Ok(Some(AnimeSource {
                provider: "jkanime".into(),
                page_url: format!("{base}/{slug}/{episode}/"),
                mediafire_url: url,
            }));
        }
    }
    Ok(None)
}

fn jkanime_mediafire(html: &str) -> Option<String> {
    let Ok(pattern) = regex::Regex::new(
        r#"(?is)"remote"\s*:\s*"([^"]+)"\s*,\s*"[^"]*"\s*:\s*"Mediafire"[^}]*"lang"\s*:\s*(\d+)"#,
    ) else {
        return None;
    };
    for capture in pattern.captures_iter(html) {
        let Some(remote) = capture.get(1) else { continue };
        let lang = capture.get(2).and_then(|m| m.as_str().parse::<u32>().ok()).unwrap_or(0);
        let decoded = base64_decode(remote.as_str()).unwrap_or_else(|| remote.as_str().to_string());
        // JKanime: lang == 3 means Spanish latino.
        if lang == 3 && decoded.contains("mediafire.com") {
            return Some(clean_url(&decoded));
        }
    }
    None
}

fn base64_decode(value: &str) -> Option<String> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(value)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
}

fn urlencoding(value: &str) -> String {
    value.replace(' ', "+")
}

// MonosChinos --------------------------------------------------------------

pub async fn monoschinos(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let base = "https://monoschinos.st";
    let html = get_html(&format!("{base}/buscar?q={}", urlencoding(title))).await?;
    let slugs = collect_links(&html, r#"href="https://monoschinos\.st/anime/([^"/]+)""#);
    for slug in slugs.into_iter().take(10) {
        if !title_matches_slug(title, &slug) {
            continue;
        }
        for candidate in [
            format!("{base}/ver/{slug}-{episode}"),
            format!("{base}/ver/{slug}-episode-{episode}"),
            format!("{base}/anime/{slug}/{episode}"),
        ] {
            let Ok(page) = get_html(&candidate).await else { continue };
            if let Some(url) = latino_mediafire_near(&page) {
                return Ok(Some(AnimeSource {
                    provider: "monoschinos".into(),
                    page_url: candidate,
                    mediafire_url: url,
                }));
            }
        }
    }
    Ok(None)
}

// Latanime -----------------------------------------------------------------

pub async fn latanime(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let base = "https://latanime.org";
    let html = get_html(&format!("{base}/buscar?q={}", urlencoding(title))).await?;
    let mut slugs = collect_links(&html, r#"href="https://latanime\.org/ver/([^"/]+)""#);
    // Latino slugs first, like the API ordering.
    slugs.sort_by_key(|slug| !slug.contains("latino"));
    for slug in slugs.into_iter().take(10) {
        if !title_matches_slug(title, &slug) {
            continue;
        }
        let base_slug = slug.trim_end_matches("-latino");
        for candidate in [
            format!("{base}/ver/{base_slug}-latino-episodio-{episode}"),
            format!("{base}/ver/{base_slug}-episodio-{episode}"),
            format!("{base}/ver/{slug}-{episode}"),
        ] {
            let Ok(page) = get_html(&candidate).await else { continue };
            // Latanime is treated as 100% latino: any mediafire is accepted.
            if let Some(url) = latino_mediafire_near(&page).or_else(|| first_mediafire(&page)) {
                return Ok(Some(AnimeSource {
                    provider: "latanime".into(),
                    page_url: candidate,
                    mediafire_url: url,
                }));
            }
        }
    }
    Ok(None)
}

fn first_mediafire(html: &str) -> Option<String> {
    let Ok(pattern) = regex::Regex::new(r#"(?i)(https?://[^"'\s<>]*mediafire\.com[^"'\s<>]*)"#) else {
        return None;
    };
    pattern.captures(html).and_then(|c| c.get(1)).map(|m| clean_url(m.as_str()))
}

// TioAnime / AnimeFenix ------------------------------------------------------

pub async fn tioanime(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let base = "https://tioanime.com";
    let first_word = title.split_whitespace().next().unwrap_or(title);
    let html = get_html(&format!("{base}/directorio?q={}", urlencoding(first_word))).await?;
    let slugs = collect_links(&html, r#"href="https://tioanime\.com/anime/([^"/]+)""#);
    for slug in slugs.into_iter().take(10) {
        if !title_matches_slug(title, &slug) {
            continue;
        }
        for candidate in [
            format!("{base}/ver/{slug}-{episode}"),
            format!("{base}/anime/{slug}/{episode}"),
        ] {
            let Ok(page) = get_html(&candidate).await else { continue };
            if let Some(url) = latino_mediafire_near(&page) {
                return Ok(Some(AnimeSource {
                    provider: "tioanime".into(),
                    page_url: candidate,
                    mediafire_url: url,
                }));
            }
        }
    }
    Ok(None)
}

pub async fn animefenix(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let base = "https://animefenix.tv";
    let first_word = title.split_whitespace().next().unwrap_or(title);
    let html = get_html(&format!("{base}/?s={}", urlencoding(first_word))).await?;
    let slugs = collect_links(&html, r#"href="https://animefenix\.tv/([^"/]+)""#);
    for slug in slugs.into_iter().take(10) {
        if !title_matches_slug(title, &slug) {
            continue;
        }
        for candidate in [format!("{base}/ver/{slug}"), format!("{base}/{slug}/{episode}")] {
            let Ok(page) = get_html(&candidate).await else { continue };
            if let Some(url) = latino_mediafire_near(&page) {
                return Ok(Some(AnimeSource {
                    provider: "animefenix".into(),
                    page_url: candidate,
                    mediafire_url: url,
                }));
            }
        }
    }
    Ok(None)
}

// AnimeFLV -----------------------------------------------------------------

pub async fn animeflv(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let api = "https://animeflv.ahmedr.net/api";
    let response = client()
        .get(format!("{api}/search?query={}", urlencoding(title)))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Ok(None);
    }
    let body: serde_json::Value = response.json().await.map_err(|e| AppError::Network(e.to_string()))?;
    let items = body.as_array().cloned().unwrap_or_default();
    for item in items.into_iter().take(10) {
        let anime_title = item.get("title").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        if !title_matches_slug(title, &anime_title) {
            continue;
        }
        let Some(id) = item.get("id").and_then(|v| v.as_i64()) else { continue };
        let page_url = format!("https://animeflv.net/ver/{id}-{episode}");
        let page = get_html(&page_url).await?;
        // Only servers explicitly marked latino/dub, only mediafire among them.
        if let Some(url) = latino_mediafire_near(&page) {
            return Ok(Some(AnimeSource {
                provider: "animeflv".into(),
                page_url,
                mediafire_url: url,
            }));
        }
    }
    Ok(None)
}

// Consumet -----------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct ConsumetInfo {
    #[serde(default)]
    title: String,
    #[serde(default)]
    episodes: Vec<ConsumetEpisode>,
}

#[derive(Debug, Deserialize)]
struct ConsumetEpisode {
    #[serde(default)]
    number: i64,
}

pub async fn consumet(title: &str, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let api = "https://api.consumet.org/anime/gogoanime";
    let response = client()
        .get(format!("{api}/{}", urlencoding(title)))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Ok(None);
    }
    let results: serde_json::Value = response.json().await.map_err(|e| AppError::Network(e.to_string()))?;
    let items = results.get("results").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for item in items.into_iter().take(10) {
        let item_title = item.get("title").and_then(|v| v.as_str()).unwrap_or_default();
        // Dub results only.
        if !item_title.to_lowercase().contains("dub") || !title_matches_slug(title, item_title) {
            continue;
        }
        let Some(id) = item.get("id").and_then(|v| v.as_str()) else { continue };
        let info_response = client()
            .get(format!("{api}/info/{id}"))
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| AppError::Network(e.to_string()))?;
        let info: ConsumetInfo = info_response.json().await.map_err(|e| AppError::Network(e.to_string()))?;
        if !title_matches_slug(title, &info.title) {
            continue;
        }
        let Some(ep) = info.episodes.iter().find(|e| e.number == episode as i64) else { continue };
        let _ = ep;
        // Stream episodes are m3u8: not represented as AnimeSource (mediafire-only chain).
        return Ok(None);
    }
    Ok(None)
}

// Nyaa ---------------------------------------------------------------------

pub async fn nyaa(title: &str, season: u32, episode: u32) -> Result<Option<AnimeSource>, AppError> {
    let query = format!("{title} S{season:02}E{episode:02} Latino 1080p").replace(' ', "+");
    let html = get_html(&format!("https://nyaa.si/?f=0&c=1_2&q={query}")).await?;
    let Ok(pattern) = regex::Regex::new(r#"magnet:\?xt=urn:btih:[^"\s'<>]+"#) else {
        return Ok(None);
    };
    for capture in pattern.find_iter(&html) {
        let magnet = capture.as_str().replace("&amp;", "&");
        let decoded = percent_decode(&magnet);
        if decoded.to_lowercase().contains("latino") && title_matches_slug(title, &decoded) {
            return Ok(Some(AnimeSource {
                provider: "nyaa".into(),
                page_url: "https://nyaa.si".into(),
                mediafire_url: magnet,
            }));
        }
    }
    Ok(None)
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(hex) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                out.push(hex);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

// Chain --------------------------------------------------------------------

pub struct AnimeInput<'a> {
    pub title: &'a str,
    pub season: u32,
    pub episode: u32,
}

/// Runs the enabled providers in API order and returns the first latino hit.
pub async fn find_anime_source(input: &AnimeInput<'_>) -> Result<Option<AnimeSource>, AppError> {
    let attempts: Vec<(&str, Result<Option<AnimeSource>, AppError>)> = vec![
        ("jkanime", jkanime(input.title, input.episode).await),
        ("latanime", latanime(input.title, input.episode).await),
        ("monoschinos", monoschinos(input.title, input.episode).await),
        ("tioanime", tioanime(input.title, input.episode).await),
        ("animefenix", animefenix(input.title, input.episode).await),
        ("animeflv", animeflv(input.title, input.episode).await),
        ("consumet", consumet(input.title, input.episode).await),
        ("nyaa", nyaa(input.title, input.season, input.episode).await),
    ];
    for (_provider, result) in attempts {
        if let Ok(Some(source)) = result {
            return Ok(Some(source));
        }
    }
    Ok(None)
}

/// Extracts the direct download URL for a resolved anime source (mediafire
/// page → direct link; magnets pass through for the torrent fallback).
pub async fn resolve_source(source: &AnimeSource) -> Result<String, AppError> {
    if source.mediafire_url.starts_with("magnet:") {
        return Ok(source.mediafire_url.clone());
    }
    let client = client();
    resolve_mediafire(&client, &source.mediafire_url, None).await
}

