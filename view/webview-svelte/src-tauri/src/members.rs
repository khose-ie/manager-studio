use ontrack_studio_common::data::MemberData;
use ontrack_studio_database::database;

use crate::error_to_frontend;

#[tauri::command]
pub async fn members_create(name: &str) -> Result<(), String>
{
    database().map_err(|e| error_to_frontend(e))?
              .members()
              .create(name)
              .map_err(|e| error_to_frontend(e))
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn members_remove(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.members().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn members_update(id: i64, data: MemberData) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .members()
              .update(id, &data.name, data.role.as_deref(), data.avatar.as_deref())
              .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn members_retrieve(id: i64) -> Result<MemberData, String>
{
    database().map_err(|e| e.to_string())?.members().retrieve(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn members_itemize() -> Result<Vec<MemberData>, String>
{
    database().map_err(|e| e.to_string())?.members().itemize().map_err(|e| e.to_string())
}
