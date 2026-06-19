use anyhow::Result;
use manager_studio_common::task::TaskStatus;
use manager_studio_database::Database;
use manager_studio_database::repositories::task::{TaskData, TaskRepository};
use rusqlite::{params, Row};

use crate::DatabaseSqlite;

pub struct TaskSqlite<DB: Database>
{
    _marker: std::marker::PhantomData<DB>,
}

impl TaskSqlite<DatabaseSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<TaskData, rusqlite::Error>
    {
        Ok(TaskData { id: row.get("id")?,
                      parent_type: row.get("parent_type")?,
                      parent_id: row.get("parent_id")?,
                      summary: row.get("summary")?,
                      status: row.get::<_, i64>("status")?.into(),
                      assign_member_id: row.get("assign_member_id")?,
                      created_at: row.get("created_at")?,
                      updated_at: row.get("updated_at")? })
    }
}

impl TaskRepository<DatabaseSqlite> for TaskSqlite<DatabaseSqlite>
{
    fn insert(
        &self, database: &DatabaseSqlite, parent_type: i64, parent_id: i64, summary: &str, assign_member_id: i64,
    ) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO task (parent_type, parent_id, summary, status, assign_member_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, strftime('%s','now'), strftime('%s','now'))",
            params![parent_type, parent_id, summary, TaskStatus::default().as_int(), assign_member_id])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM task WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseSqlite, id: i64, data: &TaskData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "UPDATE task SET parent_type = ?1, parent_id = ?2, summary = ?3, status = ?4, assign_member_id = ?5, updated_at = strftime('%s','now') WHERE id = ?6",
            params![data.parent_type, data.parent_id, &data.summary, data.status.as_int(), data.assign_member_id, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<TaskData>
    {
        let task = database.connection()
                           .prepare("SELECT id, parent_type, parent_id, summary, status, assign_member_id, created_at, updated_at FROM task WHERE id = ?1")?
                           .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement = database.connection().prepare("SELECT id, parent_type, parent_id, summary, status, assign_member_id, created_at, updated_at FROM task")?;
        let task_iter = statement.query_map([], |row| Self::row_to_data(row))?;

        task_iter.for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }
}