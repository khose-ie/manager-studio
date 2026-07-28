mod members;
mod tasks;

use anyhow::{Result, anyhow};
use ontrack_studio_configuration::Configuration;
use ontrack_studio_database::{Database, DatabaseVersion};
use ontrack_studio_database_sqlite::DatabaseSqlite;

use crate::members::{members_create, members_itemize, members_remove, members_retrieve,
                     members_update};
use crate::tasks::{tasks_create, tasks_itemize, tasks_remove, tasks_retrieve, tasks_update};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run()
{
    let mut configuration =
        Configuration::new("ontrack-studio.settings.toml").expect("Open configuration file \
                                                                   failure!");

    #[rustfmt::skip]
    open_database(configuration.data().databases.current.as_str())
        .expect("Failed to open database");

    #[rustfmt::skip]
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            members_create, 
            members_itemize,
            members_remove, 
            members_retrieve, 
            members_update, 
            tasks_create, 
            tasks_itemize, 
            tasks_remove, 
            tasks_retrieve, 
            tasks_update])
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
