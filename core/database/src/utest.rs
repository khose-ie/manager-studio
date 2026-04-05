use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::params;

use crate::Database;

pub fn setup_database(prefix: &str) -> Database
{
    let database_path = test_database_path(prefix);
    let database =
        Database::new(database_path.to_str().expect("database path should be valid utf-8"))
            .expect("should create test database");

    database.initialize().expect("should initialize test database");
    database
}

pub fn insert_member(database: &Database, name: &str) -> i64
{
    database
        .connection()
        .execute(
            "INSERT INTO member (name, created_at) VALUES (?1, strftime('%s','now'))",
            params![name],
        )
        .expect("should insert member");

    database.connection().last_insert_rowid()
}

fn test_database_path(prefix: &str) -> PathBuf
{
    let unique_id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();

    std::env::temp_dir().join(format!("manager_studio_{prefix}_{unique_id}.sqlite3"))
}