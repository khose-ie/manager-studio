use anyhow::Result;
use ontrack_studio_common::topic::{TopicPriority, TopicStatus};
use ontrack_studio_database::Database;
use ontrack_studio_database::repositories::topic::{TopicData, TopicRepository};
use rusqlite::{Row, params};

use crate::DatabaseSqlite;

pub struct TopicSqlite<DB: Database>
{
    _marker: std::marker::PhantomData<DB>,
}

impl TopicSqlite<DatabaseSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<TopicData, rusqlite::Error>
    {
        Ok(TopicData { id: row.get("id")?,
                       summary: row.get("summary")?,
                       description: row.get("description")?,
                       status: row.get::<_, i64>("status")?.into(),
                       priority: row.get::<_, i64>("priority")?.into(),
                       assign_member_id: row.get("assign_member_id")?,
                       created_at: row.get("created_at")?,
                       updated_at: row.get("updated_at")? })
    }
}

impl TopicRepository<DatabaseSqlite> for TopicSqlite<DatabaseSqlite>
{
    fn insert(&self, database: &DatabaseSqlite, summary: &str) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO topic (summary, status, priority, assign_member_id, created_at, updated_at) \
                                VALUES (?1, ?2, ?3, 0, strftime('%s','now'), strftime('%s','now'))",
            params![summary, TopicStatus::default().as_int(), TopicPriority::default().as_int()])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM topic WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseSqlite, id: i64, data: &TopicData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "UPDATE topic SET summary = ?1, status = ?2, priority = ?3, assign_member_id = ?4, updated_at = strftime('%s','now') WHERE id = ?5",
            params![data.summary, data.status.as_int(), data.priority.as_int(), data.assign_member_id, id])?;

        if let Some(description) = data.description.as_ref()
        {
            database.connection().execute("UPDATE topic SET description = ?1 WHERE id = ?2",
                                           params![description, id])?;
        }

        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<TopicData>
    {
        let topic = database.connection()
                            .prepare("SELECT * FROM topic WHERE id = ?1")?
                            .query_row([id], |row| Self::row_to_data(row))?;
        Ok(topic)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<TopicData>>
    {
        let mut topics = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM topic")?;

        #[rustfmt::skip]
        statement.query_map([], |row| Self::row_to_data(row))?
                 .for_each(|x| { x.map_or((), |topic| { topics.push(topic) }) });

        Ok(topics)
    }

    fn select_by_assigned_member(&self, database: &DatabaseSqlite, assign_member_id: i64)
                                 -> Result<Vec<TopicData>>
    {
        let mut topics = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM topic WHERE assign_member_id = ?1")?;

        statement.query_map([assign_member_id], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |topic| topics.push(topic)));

        Ok(topics)
    }

    fn select_open(&self, database: &DatabaseSqlite) -> Result<Vec<TopicData>>
    {
        let mut topics = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM topic WHERE status != ?1 AND status != ?2")?;

        #[rustfmt::skip]
        statement.query_map([TopicStatus::Done.as_int(), TopicStatus::Canceled.as_int()], 
                            |row| { Self::row_to_data(row) })?
                 .for_each(|x| x.map_or((), |topic| topics.push(topic)));

        Ok(topics)
    }

    fn select_open_by_priority(&self, database: &DatabaseSqlite, priority: TopicPriority)
                               -> Result<Vec<TopicData>>
    {
        let mut topics = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM topic WHERE status != ?1 AND status \
                                            != ?2 AND priority = ?3")?;

        #[rustfmt::skip]
        statement.query_map([TopicStatus::Done.as_int(), TopicStatus::Canceled.as_int(), priority.as_int()],
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |topic| topics.push(topic)));

        Ok(topics)
    }

    fn select_open_by_assigned_member(&self, database: &DatabaseSqlite, assign_member_id: i64)
                                      -> Result<Vec<TopicData>>
    {
        let mut topics = Vec::new();
        let mut statement =
            database.connection().prepare("SELECT * FROM topic WHERE status != ?1 AND status \
                                            != ?2 AND assign_member_id = ?3")?;

        #[rustfmt::skip]
        statement.query_map([TopicStatus::Done.as_int(), TopicStatus::Canceled.as_int(), assign_member_id],
                            |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |topic| topics.push(topic)));

        Ok(topics)
    }

    fn select_closed(&self, database: &DatabaseSqlite) -> Result<Vec<TopicData>>
    {
        let mut topics = Vec::new();
        let mut statement =
            database.connection()
                    .prepare("SELECT * FROM topic WHERE status = ?1 OR status = ?2")?;

        #[rustfmt::skip]
        statement.query_map([TopicStatus::Done.as_int(), TopicStatus::Canceled.as_int()], 
                            |row| { Self::row_to_data(row) })?
                 .for_each(|x| x.map_or((), |topic| topics.push(topic)));

        Ok(topics)
    }
}
