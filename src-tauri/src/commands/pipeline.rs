use tauri::{AppHandle, State};

use crate::services::{
    config::ConfigState,
    pipeline::{JobRegistry, PipelineJob, StartPipelineInput},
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
