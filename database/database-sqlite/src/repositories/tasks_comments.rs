use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::task_comment::{TaskCommentColumnName, TaskCommentData};
use ontrack_studio_database::repositories::TaskCommentRepo;
use rusqlite::{Connection, Row, params};

pub struct TaskCommentRepoSqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl TaskCommentRepoSqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<TaskCommentData, rusqlite::Error>
    {
        Ok(TaskCommentData { id: row.get(TaskCommentColumnName::id())?,
                             task_id: row.get(TaskCommentColumnName::task_id())?,
                             content: row.get(TaskCommentColumnName::content())?,
                             author: row.get(TaskCommentColumnName::author())?,
                             created_at: row.get(TaskCommentColumnName::created_at())?,
                             updated_at: row.get(TaskCommentColumnName::updated_at())? })
    }
}

impl TaskCommentRepo for TaskCommentRepoSqlite
{
    fn create(&self, task_id: i64, content: &str, author: i64) -> Result<i64>
    {
        let task_id_name = TaskCommentColumnName::task_id();
        let content_name = TaskCommentColumnName::content();
        let author_name = TaskCommentColumnName::author();
        let created_at_name = TaskCommentColumnName::created_at();
        let updated_at_name = TaskCommentColumnName::updated_at();

        // #[rustfmt::skip]
        let statements = format!("INSERT INTO tasks_comments ({task_id_name}, {content_name}, {author_name}, \
                                  {created_at_name}, {updated_at_name}) VALUES (?1, ?2, ?3, strftime('%s','now'), \
                                  strftime('%s','now'))");

        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, params![task_id, content, author])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = TaskCommentColumnName::id();
        let statements = format!("DELETE FROM tasks_comments WHERE {id_name} = ?1");

        self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?.execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, content: &str) -> Result<()>
    {
        let id_name = TaskCommentColumnName::id();
        let content_name = TaskCommentColumnName::content();
        let updated_at_name = TaskCommentColumnName::updated_at();

        // #[rustfmt::skip]
        let statements = format!("UPDATE tasks_comments SET {content_name} = ?1, {updated_at_name} = \
                                  strftime('%s','now') WHERE {id_name} = ?2");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![content, id])?;
        Ok(())
    }

    fn retrieve(&self, id: i64) -> Result<TaskCommentData>
    {
        let id_name = TaskCommentColumnName::id();
        let statements = format!("SELECT * FROM tasks_comments WHERE {id_name} = ?1");

        let comment = self.connection
                          .lock()
                          .map_err(|_| anyhow!("Database can't be locked."))?
                          .prepare(&statements)?
                          .query_row([id], |row| Self::row_to_data(row))?;
        Ok(comment)
    }

    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskCommentData>>
    {
        let task_id_name = TaskCommentColumnName::task_id();
        let statements = format!("SELECT * FROM tasks_comments WHERE {task_id_name} = ?1");

        let mut comments = Vec::new();
        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([task_id], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |comment| comments.push(comment)));

        Ok(comments)
    }
}
