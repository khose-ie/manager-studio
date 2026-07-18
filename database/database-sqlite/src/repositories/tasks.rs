use anyhow::Result;
use ontrack_studio_common::task::{TaskPriority, TaskStatus};
use ontrack_studio_database::Database;
use ontrack_studio_database::repositories::tasks::{TaskData, TaskRepository};
use rusqlite::{Row, params};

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
                      summary: row.get("summary")?,
                      description: row.get("description")?,
                      assign_member_id: row.get("assign_member_id")?,
                      priority: row.get("priority")?,
                      status: row.get("status")?,
                      due_date: row.get("due_date")?,
                      created_at: row.get("created_at")?,
                      updated_at: row.get("updated_at")? })
    }
}

impl TaskRepository<DatabaseSqlite> for TaskSqlite<DatabaseSqlite>
{
    fn insert(&self, database: &DatabaseSqlite, summary: &str) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO tasks (summary, assign_member_id, priority, status, created_at, updated_at) \
                                VALUES (?1, 0, ?2, ?3, strftime('%s','now'), strftime('%s','now'))",
            params![summary, TaskStatus::default().as_int(), TaskPriority::default().as_int()])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM tasks WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseSqlite, id: i64, data: &TaskData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "UPDATE tasks SET summary = ?1, assign_member_id = ?2, priority = ?3, status = ?4, \
                              updated_at = strftime('%s','now') WHERE id = ?5",
            params![data.summary, data.assign_member_id, data.priority, data.status, id])?;

        if let Some(description) = data.description.as_ref()
        {
            database.connection().execute("UPDATE tasks SET description = ?1 WHERE id = ?2",
                                           params![description, id])?;
        }

        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<TaskData>
    {
        let task = database.connection()
                            .prepare("SELECT * FROM tasks WHERE id = ?1")?
                            .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM tasks")?;

        #[rustfmt::skip]
        statement.query_map([], |row| Self::row_to_data(row))?
                 .for_each(|x| { x.map_or((), |task| { tasks.push(task) }) });

        Ok(tasks)
    }

    fn select_by_assigned_member(&self, database: &DatabaseSqlite, assign_member_id: i64)
                                 -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM tasks WHERE assign_member_id = ?1")?;

        statement.query_map([assign_member_id], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM tasks WHERE status != ?1 AND status != ?2")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Done.as_int(), TaskStatus::Canceled.as_int()], 
                            |row| { Self::row_to_data(row) })?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open_by_priority(&self, database: &DatabaseSqlite, priority: TaskPriority)
                               -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM tasks WHERE status != ?1 AND status \
                                            != ?2 AND priority = ?3")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Done.as_int(), TaskStatus::Canceled.as_int(), priority.as_int()],
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open_by_assigned_member(&self, database: &DatabaseSqlite, assign_member_id: i64)
                                      -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM tasks WHERE status != ?1 AND status \
                                            != ?2 AND assign_member_id = ?3")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Done.as_int(), TaskStatus::Canceled.as_int(), assign_member_id],
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_closed(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM tasks WHERE status = ?1 OR status = ?2")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Done.as_int(), TaskStatus::Canceled.as_int()], 
                            |row| { Self::row_to_data(row) })?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }
}
