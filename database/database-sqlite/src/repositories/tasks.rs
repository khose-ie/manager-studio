use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::TaskData;
use ontrack_studio_common::definitions::{TaskPriority, TaskStatus};
use ontrack_studio_database::repositories::TaskRepo;
use rusqlite::{Connection, Row, params};

pub struct TaskRepoSqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl TaskRepoSqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<TaskData, rusqlite::Error>
    {
        Ok(TaskData { id: row.get(TaskData::id_name())?,
                      summary: row.get(TaskData::summary_name())?,
                      description: row.get(TaskData::description_name())?,
                      assign_member_id: row.get(TaskData::assign_member_id_name())?,
                      priority: row.get(TaskData::priority_name())?,
                      status: row.get(TaskData::status_name())?,
                      due_date: row.get(TaskData::due_date_name())?,
                      created_at: row.get(TaskData::created_at_name())?,
                      updated_at: row.get(TaskData::updated_at_name())? })
    }
}

impl TaskRepo for TaskRepoSqlite
{
    fn create(&self, summary: &str) -> Result<i64>
    {
        let summary_name = TaskData::summary_name();
        let assign_member_id_name = TaskData::assign_member_id_name();
        let priority_name = TaskData::priority_name();
        let status_name = TaskData::status_name();
        let available_name = TaskData::available_name();
        let created_at_name = TaskData::created_at_name();
        let updated_at_name = TaskData::updated_at_name();

        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        #[rustfmt::skip]
        let statements = format!(
            "INSERT INTO tasks ({summary_name}, {assign_member_id_name}, {priority_name}, {status_name}, {available_name}, {created_at_name}, {updated_at_name}) \
             VALUES (?1, NULL, ?2, ?3, 1, strftime('%s','now'), strftime('%s','now'))"
        );

        #[rustfmt::skip]
        connection.execute(&statements,
                           params![summary, TaskPriority::default().as_int(), TaskStatus::default().as_int()])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = TaskData::id_name();
        let available_name = TaskData::available_name();

        let statements = format!("UPDATE tasks SET {available_name} = 0 WHERE {id_name} = ?1");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, summary: &str, description: Option<&str>,
              assign_member_id: Option<i64>, priority: i64, status: i64, due_date: Option<i64>)
              -> Result<()>
    {
        let id_name = TaskData::id_name();
        let summary_name = TaskData::summary_name();
        let description_name = TaskData::description_name();
        let assign_member_id_name = TaskData::assign_member_id_name();
        let priority_name = TaskData::priority_name();
        let status_name = TaskData::status_name();
        let due_date_name = TaskData::due_date_name();
        let updated_at_name = TaskData::updated_at_name();

        #[rustfmt::skip]
        let statements = format!(
            "UPDATE tasks SET {summary_name} = ?1, {description_name} = ?2, {assign_member_id_name} = ?3, \
             {priority_name} = ?4, {status_name} = ?5, {due_date_name} = ?6, \
             {updated_at_name} = strftime('%s','now') WHERE {id_name} = ?7",
        );

        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements,
                     params![summary, description, assign_member_id, priority, status, due_date, id])?;
        Ok(())
    }

    fn itemize(&self) -> Result<Vec<TaskData>>
    {
        let available_name = TaskData::available_name();
        let statements = format!("SELECT * FROM tasks WHERE {available_name} = 1");

        let mut tasks = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn retrieve(&self, id: i64) -> Result<TaskData>
    {
        let id_name = TaskData::id_name();
        let available_name = TaskData::available_name();
        let statements =
            format!("SELECT * FROM tasks WHERE {id_name} = ?1 AND {available_name} = 1");

        let task = self.connection
                       .lock()
                       .map_err(|_| anyhow!("Database can't be locked."))?
                       .prepare(&statements)?
                       .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn retrieve_less_status(&self, status: i64) -> Result<Vec<TaskData>>
    {
        let status_name = TaskData::status_name();
        let available_name = TaskData::available_name();
        let statements =
            format!("SELECT * FROM tasks WHERE {available_name} = 1 AND {status_name} < ?1");

        let mut tasks = Vec::new();

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .prepare(&statements)?
            .query_map([status], |row| Self::row_to_data(row))?
            .for_each(|x| x.map_or((), |task| tasks.push(task)));
        Ok(tasks)
    }
}
