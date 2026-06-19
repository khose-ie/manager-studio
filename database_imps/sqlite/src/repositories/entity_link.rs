use anyhow::Result;
use manager_studio_common::entity::LinkRelation;
use manager_studio_database::Database;
use manager_studio_database::repositories::entity_link::{EntityLinkData, EntityLinkRepository};
use rusqlite::{params, Row};

use crate::DatabaseSqlite;

pub struct EntityLinkSqlite<DB: Database>
{
    _marker: std::marker::PhantomData<DB>,
}

impl EntityLinkSqlite<DatabaseSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<EntityLinkData, rusqlite::Error>
    {
        Ok(EntityLinkData { id: row.get("id")?,
                            source_type: row.get("source_type")?,
                            source_id: row.get("source_id")?,
                            target_type: row.get("target_type")?,
                            target_id: row.get("target_id")?,
                            relation: row.get::<_, i64>("relation")?.into(),
                            created_at: row.get("created_at")? })
    }
}

impl EntityLinkRepository<DatabaseSqlite> for EntityLinkSqlite<DatabaseSqlite>
{
    fn insert(
        &self, database: &DatabaseSqlite, source_type: i64, source_id: i64, target_type: i64, target_id: i64, relation: LinkRelation,
    ) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO entity_link (source_type, source_id, target_type, target_id, relation, created_at) VALUES (?1, ?2, ?3, ?4, ?5, strftime('%s','now'))",
            params![source_type, source_id, target_type, target_id, relation.as_int()])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM entity_link WHERE id = ?1", [id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<EntityLinkData>
    {
        let entity_link = database.connection()
                                  .prepare("SELECT id, source_type, source_id, target_type, target_id, relation, created_at FROM entity_link WHERE id = ?1")?
                                  .query_row([id], |row| Self::row_to_data(row))?;
        Ok(entity_link)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<EntityLinkData>>
    {
        let mut entity_links = Vec::new();
        let mut statement = database.connection().prepare("SELECT id, source_type, source_id, target_type, target_id, relation, created_at FROM entity_link")?;
        let entity_link_iter = statement.query_map([], |row| Self::row_to_data(row))?;

        entity_link_iter.for_each(|x| x.map_or((), |entity_link| entity_links.push(entity_link)));

        Ok(entity_links)
    }
}