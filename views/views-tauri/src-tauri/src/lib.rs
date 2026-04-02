mod database;
mod task;

use manager_studio_database::Database;

use crate::task::get_tasks;
use database::DatabaseState;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String
{
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run()
{
    let database = DatabaseState::new(
        Database::new("example/example-database.db").expect("Failed to initialize database"),
    );

    database
        .lock()
        .map_err(|e| e.to_string())
        .unwrap()
        .initialize()
        .expect("Failed to initialize database schema");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(database) // 你已有
        .invoke_handler(tauri::generate_handler![greet, get_tasks])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
