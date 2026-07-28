use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::TaskActionData;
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
        Ok(TaskActionData { id: row.get(TaskActionData::id_name())?,
                            task_id: row.get(TaskActionData::task_id_name())?,
                            comment_id: row.get(TaskActionData::comment_id_name())?,
                            summary: row.get(TaskActionData::summary_name())?,
                            assign_member_id: row.get(TaskActionData::assign_member_id_name())?,
                            closed: row.get(TaskActionData::closed_name())?,
                            due_date: row.get(TaskActionData::due_date_name())?,
                            remark: row.get(TaskActionData::remark_name())?,
                            created_at: row.get(TaskActionData::created_at_name())?,
                            updated_at: row.get(TaskActionData::updated_at_name())? })
    }
}

impl TaskActionRepo for TaskActionRepoSqlite
{
    fn create(&self, task_id: i64, comment_id: i64, summary: &str, assign_member_id: i64,
              due_date: i64)
              -> Result<i64>
    {
        let task_id_name = TaskActionData::task_id_name();
        let comment_id_name = TaskActionData::comment_id_name();
        let summary_name = TaskActionData::summary_name();
        let assign_member_id_name = TaskActionData::assign_member_id_name();
        let due_date_name = TaskActionData::due_date_name();
        let closed_name = TaskActionData::closed_name();
        let created_at_name = TaskActionData::created_at_name();
        let updated_at_name = TaskActionData::updated_at_name();

        let statements = format!("INSERT INTO task_actions ({task_id_name}, {comment_id_name}, \
                                  {summary_name}, {assign_member_id_name}, {due_date_name}, \
                                  {closed_name}, {created_at_name}, {updated_at_name}) VALUES \
                                  (?1, ?2, ?3, ?4, ?5, 0, strftime('%s','now'), \
                                  strftime('%s','now'))");
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, params![task_id,
                                                comment_id,
                                                summary,
                                                assign_member_id,
                                                due_date])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = TaskActionData::id_name();
        let statements = format!("DELETE FROM task_actions WHERE {id_name} = ?1");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, summary: &str, assign_member_id: i64, due_date: i64) -> Result<()>
    {
        let id_name = TaskActionData::id_name();
        let summary_name = TaskActionData::summary_name();
        let assign_member_id_name = TaskActionData::assign_member_id_name();
        let due_date_name = TaskActionData::due_date_name();

        let statements = format!("UPDATE task_actions SET {summary_name} = ?1, \
                                  {assign_member_id_name} = ?2, {due_date_name} = ?3 WHERE \
                                  {id_name} = ?4");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![summary, assign_member_id, due_date, id])?;
        Ok(())
    }

    fn update_to_close(&self, id: i64, remark: Option<&str>) -> Result<()>
    {
        let id_name = TaskActionData::id_name();
        let closed_name = TaskActionData::closed_name();
        let remark_name = TaskActionData::remark_name();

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
        let id_name = TaskActionData::id_name();
        let closed_name = TaskActionData::closed_name();
        let remark_name = TaskActionData::remark_name();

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
        let id_name = TaskActionData::id_name();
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
        let task_id_name = TaskActionData::task_id_name();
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
        let comment_id_name = TaskActionData::comment_id_name();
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
        let assign_member_id_name = TaskActionData::assign_member_id_name();
        let statements = format!("SELECT * FROM task_actions WHERE {assign_member_id_name} = ?1");

        let mut actions = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([member_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |action| actions.push(action)));
        Ok(actions)
    }
}
