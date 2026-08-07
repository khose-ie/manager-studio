use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::task_action::{TaskActionColumnName, TaskActionData};
use ontrack_studio_database::repositories::TaskActionRepo;
use rusqlite::{Connection, Row, params};

pub struct TaskActionRepoSqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl TaskActionRepoSqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<TaskActionData, rusqlite::Error>
    {
        Ok(TaskActionData { id: row.get(TaskActionColumnName::id())?,
                            task_id: row.get(TaskActionColumnName::task_id())?,
                            comment_id: row.get(TaskActionColumnName::comment_id())?,
                            summary: row.get(TaskActionColumnName::summary())?,
                            assignee: row.get(TaskActionColumnName::assignee())?,
                            closed: row.get(TaskActionColumnName::closed())?,
                            due_date: row.get(TaskActionColumnName::due_date())?,
                            remark: row.get(TaskActionColumnName::remark())?,
                            created_at: row.get(TaskActionColumnName::created_at())?,
                            updated_at: row.get(TaskActionColumnName::updated_at())? })
    }
}

impl TaskActionRepo for TaskActionRepoSqlite
{
    fn create(&self, task_id: i64, comment_id: i64, summary: &str, assignee: i64,
              due_date: i64)
              -> Result<i64>
    {
        let task_id_name = TaskActionColumnName::task_id();
        let comment_id_name = TaskActionColumnName::comment_id();
        let summary_name = TaskActionColumnName::summary();
        let assignee_name = TaskActionColumnName::assignee();
        let due_date_name = TaskActionColumnName::due_date();
        let closed_name = TaskActionColumnName::closed();
        let created_at_name = TaskActionColumnName::created_at();
        let updated_at_name = TaskActionColumnName::updated_at();

        let statements = format!("INSERT INTO task_actions ({task_id_name}, {comment_id_name}, \
                                  {summary_name}, {assignee_name}, {due_date_name}, \
                                  {closed_name}, {created_at_name}, {updated_at_name}) VALUES \
                                  (?1, ?2, ?3, ?4, ?5, 0, strftime('%s','now'), \
                                  strftime('%s','now'))");
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, params![task_id,
                                                comment_id,
                                                summary,
                                                assignee,
                                                due_date])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = TaskActionColumnName::id();
        let statements = format!("DELETE FROM task_actions WHERE {id_name} = ?1");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, summary: &str, assignee: i64, due_date: i64) -> Result<()>
    {
        let id_name = TaskActionColumnName::id();
        let summary_name = TaskActionColumnName::summary();
        let assignee_name = TaskActionColumnName::assignee();
        let due_date_name = TaskActionColumnName::due_date();

        let statements = format!("UPDATE task_actions SET {summary_name} = ?1, \
                                  {assignee_name} = ?2, {due_date_name} = ?3 WHERE \
                                  {id_name} = ?4");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![summary, assignee, due_date, id])?;
        Ok(())
    }

    fn update_to_close(&self, id: i64, remark: Option<&str>) -> Result<()>
    {
        let id_name = TaskActionColumnName::id();
        let closed_name = TaskActionColumnName::closed();
        let remark_name = TaskActionColumnName::remark();

        let statements = format!("UPDATE task_actions SET {closed_name} = 1, {remark_name} = ?1 \
                                  WHERE {id_name} = ?2");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![remark, id])?;
        Ok(())
    }

    fn update_to_reopen(&self, id: i64, remark: Option<&str>) -> Result<()>
    {
        let id_name = TaskActionColumnName::id();
        let closed_name = TaskActionColumnName::closed();
        let remark_name = TaskActionColumnName::remark();

        let statements = format!("UPDATE task_actions SET {closed_name} = 0, {remark_name} = ?1 \
                                  WHERE {id_name} = ?2");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![remark, id])?;
        Ok(())
    }

    fn retrieve(&self, id: i64) -> Result<TaskActionData>
    {
        let id_name = TaskActionColumnName::id();
        let statements = format!("SELECT * FROM task_actions WHERE {id_name} = ?1");

        let action = self.connection
                         .lock()
                         .map_err(|_| anyhow!("Database can't be locked."))?
                         .prepare(&statements)?
                         .query_row([id], |row| Self::row_to_data(row))?;
        Ok(action)
    }

    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskActionData>>
    {
        let task_id_name = TaskActionColumnName::task_id();
        let statements = format!("SELECT * FROM task_actions WHERE {task_id_name} = ?1");

        let mut actions = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([task_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |action| actions.push(action)));
        Ok(actions)
    }

    fn retrieve_by_comment(&self, comment_id: i64) -> Result<Vec<TaskActionData>>
    {
        let comment_id_name = TaskActionColumnName::comment_id();
        let statements = format!("SELECT * FROM task_actions WHERE {comment_id_name} = ?1");

        let mut actions = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([comment_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |action| actions.push(action)));
        Ok(actions)
    }

    fn retrieve_by_assignee(&self, member_id: i64) -> Result<Vec<TaskActionData>>
    {
        let assignee_name = TaskActionColumnName::assignee();
        let statements = format!("SELECT * FROM task_actions WHERE {assignee_name} = ?1");

        let mut actions = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([member_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |action| actions.push(action)));
        Ok(actions)
    }
}
