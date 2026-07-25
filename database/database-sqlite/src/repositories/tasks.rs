use std::sync::{Arc, Mutex};

use anyhow::Result;
use ontrack_studio_common::task::{TaskData, TaskPriority, TaskStatus};
use ontrack_studio_database::repositories::TaskRepository;
use rusqlite::{Connection, Row, params};

pub struct TaskRepositorySqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl TaskRepositorySqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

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

impl TaskRepository for TaskRepositorySqlite
{
    fn create(&self, summary: &str) -> Result<()>
    {
        #[rustfmt::skip]
        self.connection
                .lock().map_err(|_| anyhow::anyhow!("Database can't be locked."))?
                .execute("INSERT INTO tasks (summary, assign_member_id, priority, status, available, created_at, updated_at) \
                            VALUES (?1, NULL, ?2, ?3, 1, strftime('%s','now'), strftime('%s','now'))",
                         params![summary, TaskPriority::default().as_int(), TaskStatus::default().as_int()])?;
        Ok(())
    }

    fn remove(&self, id: i64) -> Result<()>
    {
        self.connection
            .lock()
            .map_err(|_| anyhow::anyhow!("Database can't be locked."))?
            .execute("UPDATE tasks SET available = 0 WHERE id = ?1", params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, data: &TaskData) -> Result<()>
    {
        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow::anyhow!("Database can't be locked."))?
            .execute("UPDATE tasks SET summary = ?1, assign_member_id = ?2, priority = ?3, \
                      status = ?4, updated_at = strftime('%s','now') WHERE id = ?5",
                     params![data.summary, data.assign_member_id, data.priority, data.status, id])?;

        if let Some(description) = data.description.as_ref()
        {
            self.connection
                .lock()
                .map_err(|_| anyhow::anyhow!("Database can't be locked."))?
                .execute("UPDATE tasks SET description = ?1 WHERE id = ?2", params![description,
                                                                                    id])?;
        }

        Ok(())
    }

    fn search(&self, id: i64) -> Result<TaskData>
    {
        let task = self.connection
                       .lock()
                       .map_err(|_| anyhow::anyhow!("Database can't be locked."))?
                       .prepare("SELECT * FROM tasks WHERE id = ?1 AND available = 1")?
                       .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn list(&self) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow::anyhow!("Database can't be locked."))?;
        connection.prepare("SELECT * FROM tasks WHERE available = 1")?
                  .query_map([], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }
}
