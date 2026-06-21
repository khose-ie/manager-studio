// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::Serialize;
use ontrack_studio_database_sqlite::DatabaseSqlite;
use ontrack_studio_database::Database;
use rusqlite::{params};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[derive(Serialize)]
struct MemberDto {
    id: i64,
    name: String,
    role: String,
    active: bool,
    active_due_date: Option<i64>,
    created_at: i64,
    updated_at: i64,
}

#[derive(Serialize)]
struct TopicDto {
    id: i64,
    summary: String,
    description: Option<String>,
    status: i64,
    priority: i64,
    assign_member_id: i64,
    created_at: i64,
    updated_at: i64,
}

fn db_path() -> String {
    // simple local DB file; can be improved to use app data dir
    "ontrack.db".to_string()
}

#[tauri::command]
fn list_members() -> Result<Vec<MemberDto>, String> {
    let db = DatabaseSqlite::new(&db_path()).map_err(|e| e.to_string())?;
    db.initialize(1).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let mut stmt = conn.prepare("SELECT id, name, role, active, active_due_date, created_at, updated_at FROM member").map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(MemberDto {
                id: row.get(0)?,
                name: row.get(1)?,
                role: row.get(2)?,
                active: row.get(3)?,
                active_due_date: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut members = Vec::new();
    for r in rows {
        members.push(r.map_err(|e| e.to_string())?);
    }
    Ok(members)
}

#[tauri::command]
fn add_member(name: &str, role: &str) -> Result<(), String> {
    let db = DatabaseSqlite::new(&db_path()).map_err(|e| e.to_string())?;
    db.initialize(1).map_err(|e| e.to_string())?;
    let conn = db.connection();
    conn.execute("INSERT INTO member (name, role, active, created_at, updated_at) VALUES (?1, ?2, 1, strftime('%s','now'), strftime('%s','now'))", params![name, role]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn remove_member(id: i64) -> Result<(), String> {
    let db = DatabaseSqlite::new(&db_path()).map_err(|e| e.to_string())?;
    db.initialize(1).map_err(|e| e.to_string())?;
    let conn = db.connection();
    conn.execute("DELETE FROM member WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn list_topics() -> Result<Vec<TopicDto>, String> {
    let db = DatabaseSqlite::new(&db_path()).map_err(|e| e.to_string())?;
    db.initialize(1).map_err(|e| e.to_string())?;
    let conn = db.connection();
    let mut stmt = conn.prepare("SELECT id, summary, description, status, priority, assign_member_id, created_at, updated_at FROM topic").map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(TopicDto {
                id: row.get(0)?,
                summary: row.get(1)?,
                description: row.get(2)?,
                status: row.get::<_, i64>(3)?,
                priority: row.get::<_, i64>(4)?,
                assign_member_id: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut topics = Vec::new();
    for r in rows {
        topics.push(r.map_err(|e| e.to_string())?);
    }
    Ok(topics)
}

#[tauri::command]
fn add_topic(summary: &str) -> Result<(), String> {
    let db = DatabaseSqlite::new(&db_path()).map_err(|e| e.to_string())?;
    db.initialize(1).map_err(|e| e.to_string())?;
    let conn = db.connection();
    conn.execute("INSERT INTO topic (summary, status, priority, assign_member_id, created_at, updated_at) VALUES (?1, ?2, ?3, 0, strftime('%s','now'), strftime('%s','now'))", params![summary, 0i64, 0i64]).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, list_members, add_member, remove_member, list_topics, add_topic])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
