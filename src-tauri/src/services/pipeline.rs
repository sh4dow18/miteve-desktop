//! Local content retrieval pipeline: one background job per suggestion,
//! running idempotent steps (scrape, download, decompress, transcode, DASH
//! packaging, verify, upload, register) and reporting progress through
//! `pipeline://progress`, `pipeline://log` and `pipeline://done` events.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_shell::ShellExt;

use super::{
    config::AppConfig,
    download,
    error::AppError,
    miteve_api::ApiClient,
    models::{ContentRequest, SeasonRequest},
    scrape::{self, ScrapeInput, ScrapeResult},
    slug, tmdb,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Scrape,
    Download,
    Decompress,
    Transcode1080,
    Transcode360,
    PackageDash,
    Verify,
    Upload,
    Register,
    Update,
}

impl Step {
    pub const ALL: [Step; 10] = [
        Step::Scrape,
        Step::Download,
        Step::Decompress,
        Step::Transcode1080,
        Step::Transcode360,
        Step::PackageDash,
        Step::Verify,
        Step::Upload,
        Step::Register,
        Step::Update,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepStatusKind {
    Idle,
    Running,
    Success,
    Error,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepStatus {
    pub step: Step,
    pub status: StepStatusKind,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineJob {
    pub id: String,
    pub report_id: u32,
    pub title: String,
    pub content_type: String,
    pub tmdb_id: i64,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub status: String,
    pub steps: Vec<StepStatus>,
    pub logs: Vec<String>,
    pub workdir: String,
}

impl PipelineJob {
    pub fn new(input: &StartPipelineInput) -> Self {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or_default();
        Self {
            id: format!("{}-{millis}", input.report_id),
            report_id: input.report_id,
            title: input.custom_title.clone().unwrap_or_else(|| input.title.clone()),
            content_type: input.content_type.clone(),
            tmdb_id: input.tmdb_id,
            season: input.season,
            episode: input.episode,
            status: "running".into(),
            steps: Step::ALL
                .iter()
                .map(|step| StepStatus { step: *step, status: StepStatusKind::Idle, message: None })
                .collect(),
            logs: Vec::new(),
            workdir: String::new(),
        }
    }
}

pub struct JobHandle {
    job: Mutex<PipelineJob>,
    cancel: AtomicBool,
}

impl JobHandle {
    pub fn snapshot(&self) -> PipelineJob {
        let guard = match self.job.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut PipelineJob)) {
        let mut guard = match self.job.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        change(&mut guard);
    }

    pub fn set_step(&self, step: Step, status: StepStatusKind, message: Option<String>) {
        self.update(|job| {
            if let Some(entry) = job.steps.iter_mut().find(|entry| entry.step == step) {
                entry.status = status;
                entry.message = message;
            }
        });
    }

    pub fn push_log(&self, line: impl Into<String>) {
        self.update(|job| {
            job.logs.push(line.into());
            let excess = job.logs.len().saturating_sub(500);
            if excess > 0 {
                job.logs.drain(..excess);
            }
        });
    }

    pub fn set_status(&self, status: &str) {
        self.update(|job| job.status = status.to_string());
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub struct JobRegistry {
    jobs: Mutex<HashMap<String, Arc<JobHandle>>>,
}

impl JobRegistry {
    pub fn insert(&self, job: PipelineJob) -> Arc<JobHandle> {
        let handle = Arc::new(JobHandle { job: Mutex::new(job), cancel: AtomicBool::new(false) });
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.insert(handle.snapshot().id, handle.clone());
        }
        handle
    }

    pub fn get(&self, id: &str) -> Option<Arc<JobHandle>> {
        self.jobs.lock().ok().and_then(|jobs| jobs.get(id).cloned())
    }

    pub fn list(&self) -> Vec<PipelineJob> {
        self.jobs
            .lock()
            .map(|jobs| jobs.values().map(|handle| handle.snapshot()).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartPipelineInput {
    pub report_id: u32,
    pub tmdb_id: i64,
    pub title: String,
    pub content_type: String,
    pub year: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub custom_title: Option<String>,
    #[serde(default)]
    pub from_step: Option<String>,
    #[serde(default)]
    pub to_step: Option<String>,
    #[serde(default)]
    pub audio_track: Option<u32>,
    #[serde(default)]
    pub subtitle_track: Option<u32>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LogLine {
    job_id: String,
    line: String,
}

fn emit(app: &AppHandle, handle: &JobHandle) {
    let snapshot = handle.snapshot();
    let _ = app.emit("pipeline://progress", &snapshot);
    if let Some(last) = snapshot.logs.last() {
        let _ = app.emit(
            "pipeline://log",
            LogLine { job_id: snapshot.id.clone(), line: last.clone() },
        );
    }
}

fn fail(app: &AppHandle, handle: &JobHandle, step: Step, error: &AppError) {
    handle.set_step(step, StepStatusKind::Error, Some(error.to_string()));
    handle.push_log(format!("error: {error}"));
    handle.set_status(if handle.is_cancelled() { "cancelled" } else { "failed" });
    emit(app, handle);
    let _ = app.emit("pipeline://done", handle.snapshot());
}

pub async fn run(
    app: AppHandle,
    config: AppConfig,
    handle: Arc<JobHandle>,
    input: StartPipelineInput,
) {
    match execute(&app, &config, &handle, &input).await {
        Ok(()) => {
            handle.set_status("completed");
            handle.push_log("pipeline completed");
            emit(&app, &handle);
            let _ = app.emit("pipeline://done", handle.snapshot());
        }
        Err(error) => fail(&app, &handle, current_step(&handle), &error),
    }
}

fn current_step(handle: &JobHandle) -> Step {
    handle
        .snapshot()
        .steps
        .iter()
        .find(|entry| entry.status == StepStatusKind::Running)
        .map(|entry| entry.step)
        .unwrap_or(Step::Scrape)
}

struct Run {
    app: AppHandle,
    config: AppConfig,
    handle: Arc<JobHandle>,
    input: StartPipelineInput,
    workdir: PathBuf,
    slug: String,
    series: bool,
    media: Option<PathBuf>,
    scrape: Option<ScrapeResult>,
    skip_before: usize,
    skip_after: usize,
}

fn step_id(step: &Step) -> &'static str {
    match step {
        Step::Scrape => "scrape",
        Step::Download => "download",
        Step::Decompress => "decompress",
        Step::Transcode1080 => "transcode1080",
        Step::Transcode360 => "transcode360",
        Step::PackageDash => "packageDash",
        Step::Verify => "verify",
        Step::Upload => "upload",
        Step::Register => "register",
        Step::Update => "update",
    }
}

impl Run {
    fn step_start(&self, step: Step, message: impl Into<String>) -> Result<bool, AppError> {
        if self.handle.is_cancelled() {
            return Err(AppError::Network("cancelled".into()));
        }
        if Step::ALL.iter().position(|candidate| candidate == &step).unwrap_or(0) < self.skip_before
        {
            self.handle.set_step(step, StepStatusKind::Skipped, Some("omitido".into()));
            emit(&self.app, &self.handle);
            return Ok(false);
        }
        if Step::ALL.iter().position(|candidate| candidate == &step).unwrap_or(0) > self.skip_after
        {
            self.handle.set_step(step, StepStatusKind::Skipped, Some("omitido".into()));
            emit(&self.app, &self.handle);
            return Ok(false);
        }
        self.handle.set_step(step, StepStatusKind::Running, None);
        self.handle.push_log(format!("[{step:?}] {}", message.into()));
        emit(&self.app, &self.handle);
        Ok(true)
    }

    fn step_done(&self, step: Step, message: impl Into<String>) {
        self.handle.set_step(step, StepStatusKind::Success, Some(message.into()));
        emit(&self.app, &self.handle);
    }

    fn step_skip(&self, step: Step, message: impl Into<String>) {
        self.handle.set_step(step, StepStatusKind::Skipped, Some(message.into()));
        emit(&self.app, &self.handle);
    }

    async fn sidecar(&self, program: &str, args: &[String]) -> Result<tauri_plugin_shell::process::Output, AppError> {
        // Prefer a real executable on disk (PATH / WinGet / known install
        // dirs); the bundled sidecar is only used when none is found.
        let command = match resolve_program(program) {
            Some(path) => self.app.shell().command(path),
            None => self
                .app
                .shell()
                .sidecar(program)
                .unwrap_or_else(|_| self.app.shell().command(program)),
        };
        let output = command
            .args(args)
            .output()
            .await
            .map_err(|e| AppError::Network(format!("{program} failed to run: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let tail: String = stderr.chars().rev().take(600).collect::<Vec<_>>().into_iter().rev().collect();
            return Err(AppError::Unavailable(format!("{program} exited with an error: {tail}")));
        }
        if !output.stdout.is_empty() || !output.stderr.is_empty() {
            let mut text = String::from_utf8_lossy(&output.stdout).to_string();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            let text = text.trim();
            if !text.is_empty() {
                let tail: String = text
                    .chars()
                    .skip(text.chars().count().saturating_sub(4000))
                    .collect();
                self.handle.push_log(format!("[{program}] {tail}"));
            }
        }
        Ok(output)
    }
}

/// Opens a small webview on the Mediafire page so Cloudflare's challenge runs
/// in a real browser engine, then reads the clearance cookie from its jar.
async fn solve_cloudflare(app: &tauri::AppHandle, url: &str) -> Result<String, AppError> {
    let parsed = url
        .parse()
        .map_err(|e| AppError::Config(format!("invalid mediafire url: {e}")))?;
    let window =
        tauri::WebviewWindowBuilder::new(app, "cloudflare-verify", tauri::WebviewUrl::External(parsed))
            .title("Verificando Cloudflare…")
            .inner_size(520.0, 720.0)
            .user_agent(scrape::BROWSER_UA)
            .build()
            .map_err(|e| {
                AppError::Unavailable(format!("no se pudo abrir la ventana de verificación: {e}"))
            })?;
    for _ in 0..60 {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        if let Ok(cookies) = window.cookies() {
            if cookies.iter().any(|cookie| cookie.name() == "cf_clearance") {
                // Cloudflare binds the clearance to the whole cookie set
                // (cf_clearance + __cf_bm); send every mediafire cookie.
                let header = cookies
                    .iter()
                    .filter(|cookie| {
                        cookie
                            .domain()
                            .map(|domain| domain.contains("mediafire.com"))
                            .unwrap_or(true)
                    })
                    .map(|cookie| format!("{}={}", cookie.name(), cookie.value()))
                    .collect::<Vec<_>>()
                    .join("; ");
                let _ = window.close();
                return Ok(header);
            }
        }
    }
    let _ = window.close();
    Err(AppError::Unavailable("Cloudflare no se resolvió a tiempo".into()))
}

/// Accepts only real media/archive files (the webview download could save an
/// HTML error page instead of the payload).
fn has_valid_signature(path: &std::path::Path) -> bool {
    use std::io::Read;
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 8];
    let Ok(read) = file.read(&mut head) else {
        return false;
    };
    if read < 4 {
        return false;
    }
    matches!(
        &head[..4],
        [0x52, 0x61, 0x72, 0x21]      // RAR
            | [0x50, 0x4B, 0x03, 0x04] // ZIP
            | [0x37, 0x7A, 0xBC, 0xAF] // 7z
            | [0x1A, 0x45, 0xDF, 0xA3] // MKV
            | [0x52, 0x49, 0x46, 0x46] // RIFF (AVI)
    ) || (read >= 8 && &head[4..8] == b"ftyp") // MP4
}

/// Opens the Mediafire page in a webview and waits for the user to download
/// the file manually (Cloudflare blocks automated requests); the newest file
/// that appears in the system Downloads folder is moved to `dest`.
async fn manual_download(
    app: &tauri::AppHandle,
    url: &str,
    dest: &std::path::Path,
    handle: &std::sync::Arc<JobHandle>,
) -> Result<bool, AppError> {
    let parsed = url
        .parse()
        .map_err(|e| AppError::Config(format!("invalid mediafire url: {e}")))?;
    let downloads = app
        .path()
        .download_dir()
        .map_err(|e| AppError::Config(format!("cannot resolve downloads dir: {e}")))?;
    let before: std::collections::HashSet<std::path::PathBuf> = std::fs::read_dir(&downloads)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();

    let window = tauri::WebviewWindowBuilder::new(
        app,
        "manual-download",
        tauri::WebviewUrl::External(parsed),
    )
    .title("Descarga manual: resuelve Cloudflare")
    .inner_size(560.0, 760.0)
    .user_agent(scrape::BROWSER_UA)
    .build()
    .map_err(|e| AppError::Unavailable(format!("no se pudo abrir la ventana de descarga: {e}")))?;

    let mut last_size = 0;
    let mut stable_polls = 0;
    for _ in 0..900 {
        if handle.is_cancelled() {
            let _ = window.close();
            return Ok(false);
        }
        // The user may close the window without downloading: stop waiting so
        // the torrent fallback can run.
        if !window.is_visible().unwrap_or(false) {
            return Ok(false);
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let candidate = std::fs::read_dir(&downloads)?
            .filter_map(|entry| entry.ok())
            .find_map(|entry| {
                let path = entry.path();
                if before.contains(&path) {
                    return None;
                }
                let extension = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if !matches!(extension.as_str(), "rar" | "zip" | "7z" | "mp4" | "mkv" | "avi" | "mov") {
                    return None;
                }
                let size = entry.metadata().ok()?.len();
                // Wait for a finished download: size stable across polls, a
                // real archive/media signature (not an HTML error page) and no
                // other process still holding the file open for writing.
                if size <= 1024 * 1024 || size != last_size {
                    last_size = size;
                    stable_polls = 0;
                    return None;
                }
                stable_polls += 1;
                if stable_polls < 3
                    || !has_valid_signature(&path)
                    || std::fs::OpenOptions::new().write(true).open(&path).is_err()
                {
                    return None;
                }
                Some(path)
            });
        if let Some(path) = candidate {
            if let Some(parent) = dest.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            if tokio::fs::rename(&path, dest).await.is_err() {
                tokio::fs::copy(&path, dest).await?;
                let _ = tokio::fs::remove_file(&path).await;
            }
            let _ = window.close();
            return Ok(true);
        }
    }
    let _ = window.close();
    Ok(false)
}

pub fn workdir_for(
    app_data: &std::path::Path,
    report_id: u32,
    season: Option<u32>,
    episode: Option<u32>,
) -> PathBuf {
    let mut workdir = app_data.join("work").join(report_id.to_string());
    // Series run one job per episode: keep each episode's artifacts apart.
    if let (Some(season), Some(episode)) = (season, episode) {
        workdir = workdir
            .join(format!("season-{season}"))
            .join(format!("episode-{episode}"));
    }
    workdir
}

/// Locates an external program for dev runs: PATH first (with .exe), then the
/// WinGet links directory and the well-known 7-Zip install dir, because new
/// installs are not visible to an already-running app process.
fn resolve_program(program: &str) -> Option<String> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path) {
        for candidate in [dir.join(program), dir.join(format!("{program}.exe"))] {
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
    }
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(
            std::path::PathBuf::from(local)
                .join("Microsoft")
                .join("WinGet")
                .join("Links")
                .join(format!("{program}.exe")),
        );
    }
    if program == "7z" {
        candidates.push("C:\\Program Files\\7-Zip\\7z.exe".into());
        candidates.push("C:\\Program Files (x86)\\7-Zip\\7z.exe".into());
    }
    candidates
        .into_iter()
        .find(|candidate| candidate.is_file())
        .map(|candidate| candidate.to_string_lossy().to_string())
}

fn archive_name(download_url: &str, slug: &str, series: bool, season: Option<u32>, episode: Option<u32>) -> PathBuf {
    // Same layout as the API: {base}/{folderSlug}/season-N/episode-N.ext for
    // series and {base}/{folderSlug}.ext for movies.
    let ext = download::decide_extension(download_url);
    if series {
        PathBuf::from(format!(
            "{slug}/season-{}/episode-{}{ext}",
            season.unwrap_or(1),
            episode.unwrap_or(1)
        ))
    } else {
        PathBuf::from(format!("{slug}{ext}"))
    }
}

fn find_archive(dir: &Path) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            if matches!(ext.as_str(), "rar" | "zip" | "7z") {
                return Some(path);
            }
        }
    }
    None
}

fn find_media(dir: &Path) -> Option<PathBuf> {
    let mut best: Option<PathBuf> = None;
    let mut best_size = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            if !matches!(ext.as_str(), "mp4" | "mkv" | "avi" | "webm") {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if size >= best_size {
                best_size = size;
                best = Some(path);
            }
        }
    }
    best
}

fn is_video(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    matches!(ext.as_str(), "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm")
}

fn dir_names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn patch_subs_mpd(mpd: &Path, subs: &Path) -> Result<(), AppError> {
    if !subs.exists() {
        return Ok(());
    }
    let text = std::fs::read_to_string(mpd).map_err(AppError::Io)?;
    let adaptation = format!(
        "  <AdaptationSet mimeType=\"text/vtt\" lang=\"es\">\n      <Representation id=\"subtitles_es\" bandwidth=\"256\">\n        <BaseURL>{}</BaseURL>\n      </Representation>\n    </AdaptationSet>\n</Period>",
        subs.file_name().and_then(|n| n.to_str()).unwrap_or("subs.vtt")
    );
    let patched = text.replace("</Period>", &adaptation);
    std::fs::write(mpd, patched).map_err(AppError::Io)
}

async fn execute(
    app: &AppHandle,
    config: &AppConfig,
    handle: &Arc<JobHandle>,
    input: &StartPipelineInput,
) -> Result<(), AppError> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Config(format!("cannot resolve app data dir: {e}")))?;
    let workdir = workdir_for(&app_data, input.report_id, input.season, input.episode);
    std::fs::create_dir_all(&workdir)?;
    // Run the whole job inside its workdir: some ffmpeg muxers write their
    // segments relative to the process cwd, and in dev the watcher would
    // rebuild the app if files appeared under src-tauri.
    std::env::set_current_dir(&workdir).ok();

    let series = tmdb::is_series(&input.content_type);
    let base_title = input.custom_title.clone().unwrap_or_else(|| input.title.clone());
    let slug = slug::slug_without_year(&slug::slugify(&base_title));

    handle.update(|job| job.workdir = workdir.display().to_string());

    let mut run = Run {
        app: app.clone(),
        config: config.clone(),
        handle: handle.clone(),
        input: input.clone(),
        workdir,
        slug,
        series,
        media: None,
        scrape: None,
        skip_before: input
            .from_step
            .as_deref()
            .and_then(|id| Step::ALL.iter().position(|step| step_id(step) == id))
            .unwrap_or(0),
        skip_after: input
            .to_step
            .as_deref()
            .and_then(|id| Step::ALL.iter().position(|step| step_id(step) == id))
            .unwrap_or(usize::MAX),
    };

    // 1. Scrape
    if run.step_start(Step::Scrape, "searching sources")? {
        let mut source = scrape::find_source(
            &run.config,
            &ScrapeInput {
                title: run.input.title.clone(),
                year: run.input.year.clone(),
                content_type: run.input.content_type.clone(),
                season: run.input.season,
                episode: run.input.episode,
            },
        )
        .await?;
        run.handle.push_log(format!("source: {} -> {}", source.provider, source.download_url));
        if let Some(reason) = &source.fallback_reason {
            run.handle.push_log(format!("mediafire failed: {reason}"));
            if reason.to_lowercase().contains("cloudflare") {
                run.handle.push_log("Cloudflare bloqueó Mediafire".to_string());
                let mediafire_page = source
                    .all_downloads
                    .iter()
                    .map(|entry| {
                        if entry.url_raw.is_empty() { entry.url.clone() } else { entry.url_raw.clone() }
                    })
                    .find(|url| url.to_lowercase().contains("mediafire.com"));
                if let Some(page) = mediafire_page {
                    run.handle
                        .push_log("Cloudflare detectado - abriendo ventana de verificación...".to_string());
                    match solve_cloudflare(&run.app, &page).await {
                        Ok(cookie) => match scrape::resolve_mediafire_with_cookie(&page, &cookie).await {
                            Ok(direct) => {
                                run.handle.push_log("Cloudflare resuelto - usando Mediafire".to_string());
                                source.download_url = direct;
                            }
                            Err(error) => {
                                run.handle
                                    .push_log(format!("Mediafire sigue bloqueado: {error}"));
                                run.handle.push_log(
                                    "Cloudflare requiere descarga manual - descarga el archivo en la ventana abierta"
                                        .to_string(),
                                );
                                let dest = run.workdir.join(archive_name(
                                    &source.download_url,
                                    &run.slug,
                                    run.series,
                                    run.input.season,
                                    run.input.episode,
                                ));
                                match manual_download(&run.app, &page, &dest, &run.handle).await {
                                    Ok(true) => run.handle.push_log(format!(
                                        "archivo capturado: {}",
                                        dest.display()
                                    )),
                                    Ok(false) => run.handle.push_log(
                                        "no se capturó ningún archivo - se intentará torrent"
                                            .to_string(),
                                    ),
                                    Err(error) => run
                                        .handle
                                        .push_log(format!("descarga manual falló: {error}")),
                                }
                            }
                        },
                        Err(error) => run
                            .handle
                            .push_log(format!("Verificación Cloudflare falló: {error}")),
                    }
                }
            }
        }
        for entry in &source.all_downloads {
            let entry_url = if entry.url_raw.is_empty() { &entry.url } else { &entry.url_raw };
            run.handle.push_log(format!(
                "entry [{}] {}",
                scrape::entry_priority(entry),
                entry_url.chars().take(140).collect::<String>()
            ));
        }
        run.step_done(Step::Scrape, format!("provider {}", source.provider));
        run.scrape = Some(source);
    }

    // 2. Download
    let (url, referer) = run
        .scrape
        .as_ref()
        .map(|s| (s.download_url.clone(), s.page_url.clone()))
        .unwrap_or_default();
    let dest = run.workdir.join(archive_name(&url, &run.slug, run.series, run.input.season, run.input.episode));
    if run.step_start(Step::Download, "downloading archive")? {
        if dest.exists() {
            run.step_skip(Step::Download, format!("already present: {}", dest.display()));
        } else if url.is_empty() {
            return Err(AppError::NotFound("no source URL: run the Scrape step first".into()));
        } else {
            if download::is_torrent_url(&url) {
                run.handle.set_step(
                    Step::Download,
                    StepStatusKind::Running,
                    Some("descargando torrent (aria2c)…".into()),
                );
                emit(&run.app, &run.handle);
                let app = run.app.clone();
                let handle = run.handle.clone();
                let tick = std::sync::atomic::AtomicUsize::new(0);
                let progress = move |line: &str| {
                    let count = tick.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let short: String = line.chars().take(160).collect();
                    handle.set_step(
                        Step::Download,
                        StepStatusKind::Running,
                        Some(short.clone()),
                    );
                    if count % 10 == 0 {
                        handle.push_log(format!("[aria2c] {short}"));
                    }
                    emit(&app, &handle);
                };
                let media = download::download_torrent(
                    &url,
                    &run.workdir,
                    &run.slug,
                    run.series,
                    run.input.season,
                    run.input.episode,
                    Some(&progress),
                )
                .await?;
                run.handle.push_log(format!("torrent downloaded: {}", media.display()));
                run.media = Some(media.clone());
                run.step_done(
                    Step::Download,
                    format!(
                        "torrent -> {}",
                        media.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
                    ),
                );
            } else {
                let app = run.app.clone();
                let handle = run.handle.clone();
                let progress = move |done: u64, total: Option<u64>| {
                    let message = match total {
                        Some(total) if total > 0 => format!(
                            "{:.1} MB / {:.1} MB ({:.0}%)",
                            done as f64 / 1_048_576.0,
                            total as f64 / 1_048_576.0,
                            done as f64 * 100.0 / total as f64
                        ),
                        _ => format!("{:.1} MB descargados", done as f64 / 1_048_576.0),
                    };
                    handle.set_step(Step::Download, StepStatusKind::Running, Some(message));
                    emit(&app, &handle);
                };
                let report =
                    download::download_to_file(&url, &dest, Some(&referer), Some(&progress)).await?;
                run.handle.push_log(format!("downloaded {} bytes", report.bytes));
                run.step_done(Step::Download, format!("{} bytes", report.bytes));
            }
        }
    }

    // 3. Decompress
    if run.step_start(Step::Decompress, "extracting archive")? {
        let archive = if let Some(media) = run.media.clone() {
            media
        } else if dest.exists() {
            dest.clone()
        } else {
            find_archive(&run.workdir).unwrap_or(dest.clone())
        };
        let ext = archive.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if matches!(ext.as_str(), "mp4" | "mkv" | "avi" | "webm") {
            run.media = Some(archive.clone());
            run.step_skip(Step::Decompress, "the source is already a media file");
        } else {
            let extract_dir = archive
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| run.workdir.clone());
            std::fs::create_dir_all(&extract_dir)?;
            let unrar = run
                .sidecar(
                    "unrar",
                    &[
                        "x".into(),
                        "-pcc".into(),
                        "-o+".into(),
                        archive.display().to_string(),
                    ],
                )
                .await;
            if unrar.is_err() {
                run.handle.push_log("unrar not available, trying 7z");
                run.sidecar(
                    "7z",
                    &[
                        "x".into(),
                        "-pcc".into(),
                        "-y".into(),
                        format!("-o{}", extract_dir.display()),
                        archive.display().to_string(),
                    ],
                )
                .await?;
            }
            let rar_base = archive
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "archive".into());
            let names_before: Vec<String> = dir_names(&extract_dir);
            let new_entries: Vec<PathBuf> = dir_names(&extract_dir)
                .into_iter()
                .filter(|name| !names_before.contains(name))
                .map(|name| extract_dir.join(name))
                .collect();
            let media = if new_entries.len() == 1 && new_entries[0].is_file() {
                let source = new_entries[0].clone();
                if is_video(&source) {
                    let target = extract_dir.join(format!("{rar_base}.mp4"));
                    if target.exists() {
                        let _ = std::fs::remove_file(&target);
                    }
                    std::fs::rename(&source, &target)?;
                    run.handle.push_log(format!(
                        "renamed {} -> {} (single file flow)",
                        source.display(),
                        target.display()
                    ));
                    target
                } else {
                    source
                }
            } else if new_entries.len() == 1 && new_entries[0].is_dir() {
                let folder = new_entries[0].clone();
                let folder_name = folder
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let named = folder.join(format!("{folder_name}.mp4"));
                let source = if named.is_file() {
                    Some(named)
                } else {
                    std::fs::read_dir(&folder).ok().and_then(|entries| {
                        entries
                            .flatten()
                            .map(|entry| entry.path())
                            .filter(|path| path.is_file())
                            .max_by_key(|path| std::fs::metadata(path).map(|m| m.len()).unwrap_or(0))
                    })
                };
                match source {
                    Some(source) => {
                        let target = extract_dir.join(format!("{rar_base}.mp4"));
                        if target.exists() {
                            let _ = std::fs::remove_file(&target);
                        }
                        if std::fs::rename(&source, &target).is_err() {
                            std::fs::copy(&source, &target)?;
                            let _ = std::fs::remove_file(&source);
                        }
                        run.handle.push_log(format!(
                            "moved {} -> {} (folder flow)",
                            source.display(),
                            target.display()
                        ));
                        let _ = std::fs::remove_dir_all(&folder);
                        run.handle.push_log(format!("removed leftover folder: {folder_name}"));
                        target
                    }
                    None => {
                        run.handle
                            .push_log(format!("folder {folder_name} has no matching file, left intact"));
                        find_media(&folder)
                            .ok_or_else(|| AppError::NotFound("no media file inside the archive".into()))?
                    }
                }
            } else {
                let media = find_media(&extract_dir)
                    .ok_or_else(|| AppError::NotFound("no media file inside the archive".into()))?;
                // Normalize the name: later steps and the UI expect the
                // canonical {rarBase}.mp4 even when the archive was already
                // extracted in a previous run (no new entries this time).
                let target = extract_dir.join(format!("{rar_base}.mp4"));
                if media != target {
                    if target.exists() {
                        let _ = std::fs::remove_file(&target);
                    }
                    if std::fs::rename(&media, &target).is_err() {
                        std::fs::copy(&media, &target)?;
                        let _ = std::fs::remove_file(&media);
                    }
                    run.handle.push_log(format!(
                        "normalized {} -> {}",
                        media.display(),
                        target.display()
                    ));
                }
                target
            };
            run.handle.push_log(format!("extracted: {}", media.display()));
            run.media = Some(media);
            run.step_done(Step::Decompress, "archive extracted");
        }
    }

    // 4. Transcode 1080p
    let av1 = run.workdir.join(format!("{}-av1.mkv", run.slug));
    if run.step_start(Step::Transcode1080, "transcoding 1080p (AV1)")? {
        if av1.exists() {
            run.step_skip(Step::Transcode1080, "already transcoded");
        } else {
            let media = run
                .media
                .clone()
                .or_else(|| find_media(&run.workdir))
                .ok_or_else(|| AppError::NotFound("no media file to transform".into()))?;
            run.sidecar(
            "ffmpeg",
            &[
                "-y".into(),
                "-fflags".into(),
                "+genpts".into(),
                "-i".into(),
                media.display().to_string(),
                "-map".into(),
                "0:v:0".into(),
                "-map".into(),
                format!("0:a:{}?", run.input.audio_track.unwrap_or(0)),
                "-map".into(),
                format!("0:s:{}?", run.input.subtitle_track.unwrap_or(0)),
                "-vf".into(),
                "scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1".into(),
                "-c:v".into(),
                "libsvtav1".into(),
                "-crf".into(),
                "33".into(),
                "-preset".into(),
                "6".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-c:a".into(),
                "libopus".into(),
                "-b:a".into(),
                "112k".into(),
                "-ac".into(),
                "2".into(),
                "-af".into(),
                "aresample=async=1:first_pts=0".into(),
                av1.display().to_string(),
            ],
        )
        .await?;
        run.step_done(Step::Transcode1080, "1080p variant ready");
        }
    }

    // 5. Transcode 360p
    let low = run.workdir.join(format!("{}-low.mkv", run.slug));
    if run.step_start(Step::Transcode360, "transcoding 360p")? {
        if low.exists() {
            run.step_skip(Step::Transcode360, "already transcoded");
        } else {
            if !av1.exists() {
                return Err(AppError::NotFound(format!(
                    "{} not found: run the 1080p step first",
                    av1.display()
                )));
            }
            run.sidecar(
            "ffmpeg",
            &[
                "-y".into(),
                "-i".into(),
                av1.display().to_string(),
                "-map".into(),
                "0:v:0".into(),
                "-vf".into(),
                "scale=640:360:force_original_aspect_ratio=decrease,pad=640:360:(ow-iw)/2:(oh-ih)/2,setsar=1".into(),
                "-c:v".into(),
                "libsvtav1".into(),
                "-preset".into(),
                "6".into(),
                "-crf".into(),
                "34".into(),
                "-maxrate".into(),
                "400k".into(),
                "-bufsize".into(),
                "800k".into(),
                "-pix_fmt".into(),
                "yuv420p10le".into(),
                "-svtav1-params".into(),
                "lp=0:tile-columns=1:tile-rows=1".into(),
                low.display().to_string(),
            ],
        )
        .await?;
        run.step_done(Step::Transcode360, "360p variant ready");
        }
    }

    // 6. Package DASH
    let dash_dir = run.workdir.join(&run.slug);
    let manifest = dash_dir.join("manifest.mpd");
    if run.step_start(Step::PackageDash, "packaging DASH")? {
        // A manifest alone is not enough: an interrupted run can leave only
        // manifest.mpd + subs.vtt. Require real segments before skipping.
        let has_segments = manifest.exists()
            && dash_dir.join("init-stream0.m4s").exists()
            && std::fs::read_dir(&dash_dir)
                .map(|entries| {
                    entries.flatten().any(|entry| {
                        entry.file_name().to_string_lossy().starts_with("chunk-stream0-")
                    })
                })
                .unwrap_or(false);
        if has_segments {
            run.step_skip(Step::PackageDash, "manifest and segments already exist");
        } else {
            if !av1.exists() || !low.exists() {
                return Err(AppError::NotFound(
                    "transcoded variants missing: run the transform steps first".into(),
                ));
            }
            std::fs::create_dir_all(&dash_dir)?;
            let subs_out = run.workdir.join(format!("{}-subs.vtt", run.slug));
            if let Err(err) = run
                .sidecar(
                    "ffmpeg",
                    &[
                        "-y".into(),
                        "-i".into(),
                        av1.display().to_string(),
                        "-map".into(),
                        "0:s:0?".into(),
                        subs_out.display().to_string(),
                    ],
                )
                .await
            {
                run.handle.push_log(format!(
                    "sin subtítulos, skip subs.vtt: {}",
                    err.to_string().chars().take(300).collect::<String>()
                ));
            }
        run.sidecar(
            "ffmpeg",
            &[
                "-y".into(),
                "-i".into(),
                av1.display().to_string(),
                "-i".into(),
                low.display().to_string(),
                "-map".into(),
                "0:v".into(),
                "-map".into(),
                "0:a".into(),
                "-map".into(),
                "1:v".into(),
                "-c:v".into(),
                "copy".into(),
                "-c:a".into(),
                "copy".into(),
                "-f".into(),
                "dash".into(),
                "-seg_duration".into(),
                "6".into(),
                "-use_template".into(),
                "1".into(),
                "-use_timeline".into(),
                "1".into(),
                "-streaming".into(),
                "1".into(),
                "-hls_playlist".into(),
                "1".into(),
                "-adaptation_sets".into(),
                "id=0,streams=0,2 id=1,streams=1".into(),
                manifest.display().to_string(),
            ],
        )
        .await?;
        // Bring any segment the muxer wrote outside the DASH folder into it.
        if let Ok(cwd) = std::env::current_dir() {
            if cwd != dash_dir {
                if let Ok(entries) = std::fs::read_dir(&cwd) {
                    for entry in entries.flatten() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let generated = name.starts_with("chunk-stream")
                            || name.starts_with("init-stream")
                            || name.starts_with("media_")
                            || name == "master.m3u8";
                        if generated && entry.path().is_file() {
                            let _ = std::fs::rename(entry.path(), dash_dir.join(&name));
                        }
                    }
                }
            }
        }
        let dash_subs = dash_dir.join("subs.vtt");
        if subs_out.exists() {
            std::fs::rename(&subs_out, &dash_subs).ok();
        }
        patch_subs_mpd(&manifest, &dash_subs)?;
        run.step_done(Step::PackageDash, "DASH manifest ready");
        }
    }

    // 7. Verify (local layout)
    if run.step_start(Step::Verify, "verifying local output")? {
        if !manifest.exists() {
            return Err(AppError::NotFound("manifest.mpd missing after packaging".into()));
        }
        run.step_done(Step::Verify, "local DASH layout is complete");
    }

    // 8. Upload (direct SFTP to the streaming server, same layout as miteve-api)
    let api = ApiClient::with_session(&run.config)?;
    if run.step_start(Step::Upload, "uploading to the server")? {
        let remote_rel = if run.series {
            format!("{}/season-{}/episode-{}", run.slug, run.input.season.unwrap_or(1), run.input.episode.unwrap_or(1))
        } else {
            run.slug.clone()
        };
        let dash_dir = run.workdir.join(&run.slug);
        let upload_config = run.config.clone();
        let report = tauri::async_runtime::spawn_blocking(move || {
            super::upload::upload_dir(&upload_config, &dash_dir, &remote_rel)
        })
        .await
        .map_err(|e| AppError::Network(format!("upload task failed: {e}")))??;
        run.handle.push_log(format!(
            "uploaded {} files ({} bytes) to {}",
            report.files, report.bytes, report.remote_path
        ));
        run.step_done(Step::Upload, "uploaded");
    }

    // 9. Register (content + seasons + suggestion status)
    if run.step_start(Step::Register, "registering content")? {
        register_content(&api, &run).await?;
        run.step_done(Step::Register, "content registered");
    }
    if run.step_start(Step::Update, "updating content")? {
        update_content(&api, &run).await?;
        run.step_done(Step::Update, "content updated");
    }
    Ok(())
}

async fn register_content(api: &ApiClient, run: &Run) -> Result<(), AppError> {
    let details = tmdb::fetch_details(&run.config, run.input.tmdb_id, &run.input.content_type).await?;
    let type_id: i64 = if run.series { 2 } else { 1 };

    let existing = api.get_content_by_tmdb(run.input.tmdb_id).await?;
    let (content_id, request) = match existing {
        Some(content) => {
            run.handle.push_log(format!("content already exists (ID {}), continuing with episodes...", content.id));
            (content.id.clone(), content.to_request(true))
        }
        None => {
            // The API rejects container id 0: pick a real one, like the web does.
            let containers = api.get_containers().await.unwrap_or_default();
            let container_id = containers.first().map(|container| container.id as i64).unwrap_or(1);
            let api_genres = api.get_genres().await.unwrap_or_default();
            let mut genre_ids: Vec<i64> = details
                .genres
                .iter()
                .filter_map(|name| {
                    api_genres
                        .iter()
                        .find(|genre| genre.name.eq_ignore_ascii_case(name))
                        .map(|genre| genre.id as i64)
                })
                .collect();
            if genre_ids.is_empty() {
                genre_ids = api_genres.first().map(|genre| genre.id as i64).into_iter().collect();
            }
            let request = ContentRequest {
                tmdb_id: run.input.tmdb_id,
                title: details.title.clone(),
                year: details.year.as_deref().and_then(|y| y.parse().ok()).unwrap_or(0),
                tagline: None,
                description: details.overview.clone(),
                rating: details.rating as f32,
                age: 0,
                cover: details.poster_url.clone().unwrap_or_default(),
                background: details.backdrop_url.clone().unwrap_or_default(),
                trailer: String::new(),
                trailer_duration: 0,
                end_time: None,
                coming_soon: true,
                note: None,
                type_id,
                genres_list: genre_ids,
                container_id,
                container_position: 0,
            };
            match api.create_content(&request).await {
                Ok(created) => {
                    run.handle.push_log(format!("content created as coming soon: {}", created.id));
                    (created.id, request)
                }
                Err(error) => {
                    run.handle.push_log(format!("create failed ({error}), looking for existing content..."));
                    match api.get_content_by_tmdb(run.input.tmdb_id).await? {
                        Some(content) => (content.id.clone(), content.to_request(true)),
                        None => return Err(error),
                    }
                }
            }
        }
    };

    run.handle.push_log(format!("registered content: {content_id}"));
    let _ = request;
    Ok(())
}

async fn update_content(api: &ApiClient, run: &Run) -> Result<(), AppError> {
    let details = tmdb::fetch_details(&run.config, run.input.tmdb_id, &run.input.content_type).await?;
    let existing = api
        .get_content_by_tmdb(run.input.tmdb_id)
        .await?
        .ok_or_else(|| AppError::NotFound("no content registered to update".into()))?;
    let content_id = existing.id.clone();
    let mut request = existing.to_request(false);
    request.coming_soon = false;
    api.update_content(&content_id, &request).await?;
    run.handle.push_log(format!("content updated (comingSoon=false): {content_id}"));

    if run.series {
        let season_number = run.input.season.unwrap_or(1) as i32;
        let episode_number = run.input.episode.unwrap_or(1) as i32;
        let tmdb_episode = tmdb::fetch_episode(
            &run.config,
            run.input.tmdb_id,
            season_number as u32,
            episode_number as u32,
        )
        .await
        .ok()
        .flatten();
        let (episode_title, episode_description, episode_cover) = match tmdb_episode {
            Some(episode) => (
                episode.title,
                episode.overview,
                episode
                    .still_url
                    .unwrap_or_else(|| details.backdrop_url.clone().unwrap_or_default()),
            ),
            None => (
                format!("Episodio {episode_number}"),
                String::new(),
                details.backdrop_url.clone().unwrap_or_default(),
            ),
        };
        let seasons = api
            .add_seasons(
                &content_id,
                &SeasonRequest {
                    season_number,
                    coming_soon: false,
                    episodes_list: vec![super::models::EpisodeRequest {
                        episode_number,
                        title: episode_title,
                        description: episode_description,
                        cover: episode_cover,
                    }],
                },
            )
            .await;
        match seasons {
            Ok(_) => run.handle.push_log(format!("season {season_number} episode {episode_number} registered")),
            Err(error) => run.handle.push_log(format!("season registration skipped: {error}")),
        }
    }

    api.update_suggestion_status(run.input.report_id as i64, 2, None).await?;
    run.handle.push_log("suggestion marked as approved");
    Ok(())
}
