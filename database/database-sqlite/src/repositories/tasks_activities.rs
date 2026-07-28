use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::TaskActivityData;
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
        Ok(TaskActivityData { id: row.get(TaskActivityData::id_name())?,
                              task_id: row.get(TaskActivityData::task_id_name())?,
                              member_id: row.get(TaskActivityData::member_id_name())?,
                              field: row.get(TaskActivityData::field_name())?,
                              old_value: row.get(TaskActivityData::old_value_name())?,
                              new_value: row.get(TaskActivityData::new_value_name())?,
                              created_at: row.get(TaskActivityData::created_at_name())? })
    }
}

impl TaskActivityRepo for TaskActivityRepoSqlite
{
    fn create(&self, task_id: i64, member_id: i64, field: &str, old_value: i64, new_value: i64)
              -> Result<i64>
    {
        let task_id_name = TaskActivityData::task_id_name();
        let member_id_name = TaskActivityData::member_id_name();
        let field_name = TaskActivityData::field_name();
        let old_value_name = TaskActivityData::old_value_name();
        let new_value_name = TaskActivityData::new_value_name();

        let statements = format!("INSERT INTO task_activities ({task_id_name}, {member_id_name}, \
                                  {field_name}, {old_value_name}, {new_value_name}, created_at) \
                                  VALUES (?1, ?2, ?3, ?4, ?5, strftime('%s','now'))");
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, rusqlite::params![task_id, member_id, field, old_value,
                                                          new_value])?;
        Ok(connection.last_insert_rowid())
    }

    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskActivityData>>
    {
        let task_id_name = TaskActivityData::task_id_name();
        let statements = format!("SELECT * FROM task_activities WHERE {task_id_name} = ?1 ORDER \
                                  BY created_at DESC");

        let mut activities = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([task_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |activity| activities.push(activity)));
        Ok(activities)
    }

    fn retrieve_by_member(&self, member_id: i64) -> Result<Vec<TaskActivityData>>
    {
        let member_id_name = TaskActivityData::member_id_name();
        let statements = format!("SELECT * FROM task_activities WHERE {member_id_name} = ?1 \
                                  ORDER BY created_at DESC");

        let mut activities = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([member_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |activity| activities.push(activity)));
        Ok(activities)
    }
}
