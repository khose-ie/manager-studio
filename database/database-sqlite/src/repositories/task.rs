use anyhow::Result;
use ontrack_studio_common::entity::Entity;
use ontrack_studio_common::task::TaskStatus;
use ontrack_studio_database::Database;
use ontrack_studio_database::repositories::task::{TaskData, TaskRepository};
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
                      entity_type: row.get("entity_type")?,
                      entity_id: row.get("entity_id")?,
                      comment_id: row.get("comment_id")?,
                      summary: row.get("summary")?,
                      status: row.get::<_, i64>("status")?.into(),
                      due_date: row.get("due_date")?,
                      assign_member_id: row.get("assign_member_id")?,
                      created_at: row.get("created_at")?,
                      updated_at: row.get("updated_at")? })
    }
}

impl TaskRepository<DatabaseSqlite> for TaskSqlite<DatabaseSqlite>
{
    fn insert(&self, database: &DatabaseSqlite, entity: Entity, comment_id: i64, summary: &str,
              assign_member_id: i64)
              -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO task (entity_type, entity_id, comment_id, summary, status, due_date, assign_member_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, strftime('%s','now'), strftime('%s','now'))",
            params![entity.entity_type, entity.id, comment_id, summary, TaskStatus::default().as_int(), 0, assign_member_id])?;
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
            "UPDATE task SET entity_type = ?1, entity_id = ?2, summary = ?3, status = ?4, due_date = ?5, assign_member_id = ?6, updated_at = strftime('%s','now') WHERE id = ?7",
            params![data.entity_type, data.entity_id, &data.summary, data.status.as_int(), data.due_date, data.assign_member_id, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<TaskData>
    {
        let task = database.connection()
                           .prepare("SELECT * FROM task WHERE id = ?1")?
                           .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM task")?;

        #[rustfmt::skip]
        statement.query_map([], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_by_entity(&self, database: &DatabaseSqlite, entity: Entity) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM task WHERE entity_type = ?1 AND entity_id = ?2")?;

        #[rustfmt::skip]
        statement.query_map([entity.entity_type, entity.id], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_by_comment(&self, database: &DatabaseSqlite, comment_id: i64)
                         -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM task WHERE comment_id = ?1")?;

        #[rustfmt::skip]
        statement.query_map([comment_id], |row| Self::row_to_data(row))?
                 .for_each(|x| { x.map_or((), |task| { tasks.push(task) }) });

        Ok(tasks)
    }

    fn select_by_assigned_member(&self, database: &DatabaseSqlite, assign_member_id: i64)
                                 -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM task WHERE assign_member_id = ?1")?;

        statement.query_map([assign_member_id], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM task WHERE status != ?1 AND status != ?2")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Close.as_int(), TaskStatus::Canceled.as_int()], |row| { Self::row_to_data(row) })?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open_by_entity(&self, database: &DatabaseSqlite, entity: Entity)
                             -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM task WHERE status != ?1 AND status \
                                            != ?2 AND entity_type = ?3 AND entity_id = ?4")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Close.as_int(), TaskStatus::Canceled.as_int(), entity.entity_type, entity.id], 
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open_by_assigned_member(&self, database: &DatabaseSqlite, assign_member_id: i64)
                                      -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM task WHERE status != ?1 AND status \
                                            != ?2 AND assign_member_id = ?3")?;

        #[rustfmt::skip]
        statement.query_map([TaskStatus::Close.as_int(), TaskStatus::Canceled.as_int(), assign_member_id],
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_closed(&self, database: &DatabaseSqlite) -> Result<Vec<TaskData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM task WHERE status = ?1")?;

        statement.query_map([TaskStatus::Close.as_int()], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }
}
