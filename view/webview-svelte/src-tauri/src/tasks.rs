use ontrack_studio_common::data::TaskData;
use ontrack_studio_database::database;

use crate::error_to_frontend;

#[tauri::command]
pub async fn tasks_create(summary: &str) -> Result<(), String>
{
    database().map_err(|e| error_to_frontend(e))?
              .tasks()
              .create(summary)
              .map_err(|e| error_to_frontend(e))
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn tasks_remove(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.tasks().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tasks_update(id: i64, data: TaskData) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .tasks()
              .update(id,
                      &data.summary,
                      data.description.as_deref(),
                      data.assign_member_id,
                      data.priority,
                      data.status,
                      data.due_date)
              .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tasks_retrieve(id: i64) -> Result<TaskData, String>
{
    database().map_err(|e| e.to_string())?.tasks().retrieve(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn tasks_itemize() -> Result<Vec<TaskData>, String>
{
    database().map_err(|e| e.to_string())?.tasks().itemize().map_err(|e| e.to_string())
}
