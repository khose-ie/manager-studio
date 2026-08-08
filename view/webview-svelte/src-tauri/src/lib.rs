// mod members;
// mod tasks;
mod commands;

use anyhow::{Result, anyhow};
use ontrack_studio_configuration::Configuration;
use ontrack_studio_database::{Database, DatabaseVersion};
use ontrack_studio_database_sqlite::DatabaseSqlite;
use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run()
{
    #[cfg(debug_assertions)]
    create_frontend_api().expect("Failed to generate typescript bindings");

    let mut configuration =
        Configuration::new("ontrack-studio.settings.toml").expect("Open configuration file failure!");

    open_database(configuration.data().databases.current.as_str()).expect("Failed to open database");

    #[rustfmt::skip]
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::member::create_member,
            commands::member::update_member,
            commands::member::delete_member,
            commands::member::retrieve_member,
            commands::member::itemize_members,
            commands::task::load_column_name,
            commands::task::load_priorities_text,
            commands::task::load_status_text,
            commands::task::create_task,
            commands::task::delete_task,
            commands::task::update_task,
            commands::task::update_task_column,
            commands::task::itemize_tasks,
            commands::task::retrieve_task,
            commands::task::itemize_task_activities,
            commands::task_comment::create_task_comment,
            commands::task_comment::delete_task_comment,
            commands::task_comment::update_task_comment,
            commands::task_comment::retrieve_task_comments_by_task])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

pub fn create_frontend_api() -> Result<(), anyhow::Error>
{
    #[rustfmt::skip]
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::member::create_member,
            commands::member::update_member,
            commands::member::delete_member,
            commands::member::retrieve_member,
            commands::member::itemize_members,
            commands::task::load_column_name,
            commands::task::load_priorities_text,
            commands::task::load_status_text,
            commands::task::create_task,
            commands::task::delete_task,
            commands::task::update_task,
            commands::task::update_task_column,
            commands::task::itemize_tasks,
            commands::task::retrieve_task,
            commands::task::itemize_task_activities,
            commands::task_comment::create_task_comment,
            commands::task_comment::delete_task_comment,
            commands::task_comment::update_task_comment,
            commands::task_comment::retrieve_task_comments_by_task])
        .export(Typescript::default(), "../src/lib/api.ts")?;

    Ok(())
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
