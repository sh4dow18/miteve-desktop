use tauri::{AppHandle, Manager, State};

use crate::services::{
    config::ConfigState,
    pipeline::{workdir_for, JobRegistry, PipelineJob, StartPipelineInput},
    upload,
};

#[tauri::command]
pub fn start_pipeline(
    app: AppHandle,
    config: State<'_, ConfigState>,
    registry: State<'_, JobRegistry>,
    input: StartPipelineInput,
) -> Result<String, String> {
    let snapshot = config.snapshot()?;
    let job = PipelineJob::new(&input);
    let id = job.id.clone();
    let handle = registry.insert(job);
    tauri::async_runtime::spawn(async move {
        crate::services::pipeline::run(app, snapshot, handle, input).await;
    });
    Ok(id)
}

#[tauri::command]
pub fn get_job(registry: State<'_, JobRegistry>, job_id: String) -> Option<PipelineJob> {
    registry.get(&job_id).map(|handle| handle.snapshot())
}

#[tauri::command]
pub fn list_jobs(registry: State<'_, JobRegistry>) -> Vec<PipelineJob> {
    registry.list()
}

#[tauri::command]
pub fn cancel_job(registry: State<'_, JobRegistry>, job_id: String) -> bool {
    match registry.get(&job_id) {
        Some(handle) => {
            handle.cancel();
            true
        }
        None => false,
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkFileStatus {
    pub filename: String,
    pub exists: bool,
    pub size: u64,
}

#[tauri::command]
pub fn check_work_files(
    app: AppHandle,
    report_id: u32,
    season: Option<u32>,
    episode: Option<u32>,
    filenames: Vec<String>,
) -> Result<Vec<WorkFileStatus>, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("cannot resolve app data dir: {e}"))?;
    let workdir = workdir_for(&app_data, report_id, season, episode);
    Ok(filenames
        .into_iter()
        .map(|filename| {
            let metadata = std::fs::metadata(workdir.join(&filename)).ok();
            WorkFileStatus {
                exists: metadata.is_some(),
                size: metadata.map(|meta| meta.len()).unwrap_or(0),
                filename,
            }
        })
        .collect())
}

#[tauri::command]
pub async fn check_remote_path(
    config: State<'_, ConfigState>,
    remote_rel: String,
    is_dir: bool,
) -> Result<bool, String> {
    let snapshot = config.snapshot()?;
    tauri::async_runtime::spawn_blocking(move || {
        upload::remote_path_exists(&snapshot, &remote_rel, is_dir)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(Into::into)
}
