use ontrack_studio_common::member::MemberData;
use ontrack_studio_database::database;

use crate::error_to_frontend;

#[tauri::command]
pub async fn members_create(name: &str, role: &str) -> Result<(), String>
{
    database().map_err(|e| error_to_frontend(e))?
              .members()
              .create(name, role)
              .map_err(|e| error_to_frontend(e))
              .inspect_err(|e| println!("{e}"))
}

#[tauri::command]
pub async fn members_remove(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.members().remove(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn members_update(id: i64, data: MemberData) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.members().update(id, &data).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn members_search(id: i64) -> Result<MemberData, String>
{
    database().map_err(|e| e.to_string())?.members().search(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn members_list() -> Result<Vec<MemberData>, String>
{
    database().map_err(|e| e.to_string())?.members().list().map_err(|e| e.to_string())
}
