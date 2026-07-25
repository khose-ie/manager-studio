use anyhow::Result;
use ontrack_studio_common::action::ActionStatus;
use ontrack_studio_common::entity::Entity;
use ontrack_studio_database::{ DatabaseAccess};
use ontrack_studio_database::repositories::actions::{ActionData, ActionRepository};
use rusqlite::{Row, params};

use crate::access::DatabaseAccessSqlite;

pub struct ActionSqlite<A: DatabaseAccess>
{
    _marker: std::marker::PhantomData<A>,
}

impl ActionSqlite<DatabaseAccessSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<ActionData, rusqlite::Error>
    {
        Ok(ActionData { id: row.get("id")?,
                        summary: row.get("summary")?,
                        assign_member_id: row.get("assign_member_id")?,
                        status: row.get::<_, i64>("status")?.into(),
                        due_date: row.get("due_date")?,
                        entity_id: row.get("entity_id")?,
                        entity_type: row.get("entity_type")?,
                        comment_id: row.get("comment_id")?,
                        created_at: row.get("created_at")?,
                        updated_at: row.get("updated_at")? })
    }
}

impl ActionRepository<DatabaseAccessSqlite> for ActionSqlite<DatabaseAccessSqlite>
{
    fn insert(&self, database: &DatabaseAccessSqlite, entity: Entity, comment_id: i64, summary: &str,
              assign_member_id: i64)
              -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO actions (summary, assign_member_id, status, due_date, entity_id, entity_type, comment_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, strftime('%s','now'), strftime('%s','now'))",
            params![summary, assign_member_id, ActionStatus::default().as_int(), 0, entity.id, entity.entity_type, comment_id])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM actions WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseAccessSqlite, id: i64, data: &ActionData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "UPDATE actions SET summary = ?1, assign_member_id = ?2, status = ?3, due_date = ?4, entity_id = ?5, entity_type = ?6, updated_at = strftime('%s','now') WHERE id = ?7",
            params![&data.summary, data.assign_member_id, data.status, data.due_date, data.entity_id, data.entity_type, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<ActionData>
    {
        let task = database.connection()
                           .prepare("SELECT * FROM actions WHERE id = ?1")?
                           .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn select(&self, database: &DatabaseAccessSqlite) -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM actions")?;

        #[rustfmt::skip]
        statement.query_map([], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_by_entity(&self, database: &DatabaseAccessSqlite, entity: Entity) -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM actions WHERE entity_id = ?1 AND entity_type = ?2")?;

        #[rustfmt::skip]
        statement.query_map([entity.id, entity.entity_type], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_by_comment(&self, database: &DatabaseAccessSqlite, comment_id: i64)
                         -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM actions WHERE comment_id = ?1")?;

        #[rustfmt::skip]
        statement.query_map([comment_id], |row| Self::row_to_data(row))?
                 .for_each(|x| { x.map_or((), |task| { tasks.push(task) }) });

        Ok(tasks)
    }

    fn select_by_assigned_member(&self, database: &DatabaseAccessSqlite, assign_member_id: i64)
                                 -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM actions WHERE assign_member_id = ?1")?;

        statement.query_map([assign_member_id], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open(&self, database: &DatabaseAccessSqlite) -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM actions WHERE status != ?1 AND status != ?2")?;

        #[rustfmt::skip]
        statement.query_map([ActionStatus::Close.as_int(), ActionStatus::Canceled.as_int()], |row| { Self::row_to_data(row) })?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open_by_entity(&self, database: &DatabaseAccessSqlite, entity: Entity)
                             -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM actions WHERE status != ?1 AND status \
                                            != ?2 AND entity_type = ?3 AND entity_id = ?4")?;

        #[rustfmt::skip]
        statement.query_map([ActionStatus::Close.as_int(), ActionStatus::Canceled.as_int(), entity.entity_type, entity.id], 
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_open_by_assigned_member(&self, database: &DatabaseAccessSqlite, assign_member_id: i64)
                                      -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM actions WHERE status != ?1 AND status \
                                            != ?2 AND assign_member_id = ?3")?;

        #[rustfmt::skip]
        statement.query_map([ActionStatus::Close.as_int(), ActionStatus::Canceled.as_int(), assign_member_id],
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }

    fn select_closed(&self, database: &DatabaseAccessSqlite) -> Result<Vec<ActionData>>
    {
        let mut tasks = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM actions WHERE status = ?1")?;

        statement.query_map([ActionStatus::Close.as_int()], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |task| tasks.push(task)));

        Ok(tasks)
    }
}
