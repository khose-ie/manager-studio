// mod members;
// mod tasks;
mod commands;

use anyhow::{Result, anyhow};
use commands::*;
use ontrack_studio_configuration::Configuration;
use ontrack_studio_database::{Database, DatabaseVersion};
use ontrack_studio_database_sqlite::DatabaseSqlite;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run()
{
    let mut configuration =
        Configuration::new("ontrack-studio.settings.toml").expect("Open configuration file failure!");

    open_database(configuration.data().databases.current.as_str()).expect("Failed to open database");

    #[rustfmt::skip]
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            create_member, delete_member, update_member, retrieve_member, itemize_members,
            create_task, delete_task, update_task, retrieve_task, itemize_tasks, retrieve_task_activities_by_task, 
            create_task_comment, delete_task_comment, update_task_comment, retrieve_task_comments_by_task,
            create_task_action, delete_task_action, update_task_action, update_task_action_to_close, update_task_action_to_reopen,retrieve_task_action_by_task, retrieve_task_action_by_comment])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

pub fn open_database(path: &str) -> Result<()>
{
    let sqlite = DatabaseSqlite::new(path, "", "")?;
    let sqlite_version = DatabaseVersion::new(1, 0);

    sqlite.version()
          .or_else(|_| sqlite.initialize(&sqlite_version))?
          .acceptable_with(&sqlite_version)
          .then_some(())
          .ok_or(anyhow!("Database version mismatch, need to migrate!"))?;

    ontrack_studio_database::set_database(Box::new(sqlite))
}

pub fn error_to_frontend(err: anyhow::Error) -> String
{
    println!("{err}");
    err.to_string()
}
