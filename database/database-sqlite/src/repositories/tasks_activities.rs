use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::task_activity::{TaskActivityColumnName, TaskActivityData};
use ontrack_studio_database::repositories::TaskActivityRepo;
use rusqlite::{Connection, Row};

pub struct TaskActivityRepoSqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl TaskActivityRepoSqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<TaskActivityData, rusqlite::Error>
    {
        Ok(TaskActivityData { id: row.get(TaskActivityColumnName::id())?,
                              task_id: row.get(TaskActivityColumnName::task_id())?,
                              field: row.get(TaskActivityColumnName::field())?,
                              old_value: row.get(TaskActivityColumnName::old_value())?,
                              new_value: row.get(TaskActivityColumnName::new_value())?,
                              created_at: row.get(TaskActivityColumnName::created_at())? })
    }
}

impl TaskActivityRepo for TaskActivityRepoSqlite
{
    fn create(&self, task_id: i64, field: &str, old_value: Option<i64>, new_value: Option<i64>) -> Result<i64>
    {
        let task_id_name = TaskActivityColumnName::task_id();
        let field_name = TaskActivityColumnName::field();
        let old_value_name = TaskActivityColumnName::old_value();
        let new_value_name = TaskActivityColumnName::new_value();

        let statements = format!("INSERT INTO tasks_activities ({task_id_name}, {field_name}, {old_value_name}, \
                                  {new_value_name}, created_at) VALUES (?1, ?2, ?3, ?4, strftime('%s','now'))");
        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, rusqlite::params![task_id, field, old_value, new_value])?;
        Ok(connection.last_insert_rowid())
    }

    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskActivityData>>
    {
        let task_id_name = TaskActivityColumnName::task_id();
        let statements = format!("SELECT * FROM tasks_activities WHERE {task_id_name} = ?1 ORDER BY created_at DESC");

        let mut activities = Vec::new();
        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([task_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |activity| activities.push(activity)));
        Ok(activities)
    }
}
