use crate::services::slug;

#[tauri::command]
pub fn slugify(text: String) -> String {
    slug::slugify(&text)
}
