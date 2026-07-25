use ontrack_studio_common::task::TaskData;
use ontrack_studio_database::database;

use crate::error_to_frontend;

#[tauri::command]
pub async fn tasks_create(summary: &str) -> Result<(), String>
{
    database().map_err(|e| error_to_frontend(e))?
              .tasks()
              .create(summary)
              .map_err(|e| error_to_frontend(e))
              .inspect_err(|e| println!("{e}"))
}

#[tauri::command]
pub async fn tasks_remove(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.tasks().remove(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tasks_update(id: i64, data: TaskData) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.tasks().update(id, &data).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tasks_search(id: i64) -> Result<TaskData, String>
{
    database().map_err(|e| e.to_string())?.tasks().search(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tasks_list() -> Result<Vec<TaskData>, String>
{
    database().map_err(|e| e.to_string())?.tasks().list().map_err(|e| e.to_string())
}
