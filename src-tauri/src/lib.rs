mod commands;
mod services;

use services::config::ConfigState;
use services::pipeline::JobRegistry;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let config = ConfigState::load(app.handle())?;
            app.manage(config);
            app.manage(JobRegistry::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::config::get_config,
            commands::config::set_config,
            commands::auth::login,
            commands::auth::logout,
            commands::auth::get_session,
            commands::api::get_suggestions,
            commands::api::get_rejected_suggestions,
            commands::api::get_suggestion,
            commands::api::suggestion_exists,
            commands::api::update_suggestion_status,
            commands::api::get_content_by_tmdb,
            commands::api::get_content,
            commands::api::search_contents,
            commands::api::like_content,
            commands::api::get_containers,
            commands::api::get_genres,
            commands::api::get_profile_main,
            commands::api::create_content,
            commands::api::update_content,
            commands::api::add_seasons,
            commands::api::upload_to_server,
            commands::api::verify_dash,
            commands::tmdb::get_tmdb_details,
            commands::slug::slugify,
            commands::pipeline::start_pipeline,
            commands::pipeline::get_job,
            commands::pipeline::list_jobs,
            commands::pipeline::cancel_job,
            commands::pipeline::check_work_files,
            commands::pipeline::check_remote_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
