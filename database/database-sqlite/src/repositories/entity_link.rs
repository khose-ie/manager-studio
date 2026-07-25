use anyhow::Result;
use ontrack_studio_common::entity::{Entity, LinkRelation};
use ontrack_studio_database::DatabaseAccess;
use ontrack_studio_database::repositories::entity_link::{EntityLinkData, EntityLinkRepository};
use rusqlite::{Row, params};

use crate::access::DatabaseAccessSqlite;

pub struct EntityLinkRepositorySqlite<A: DatabaseAccess>
{
    _marker: std::marker::PhantomData<A>,
}

impl EntityLinkRepositorySqlite<DatabaseAccessSqlite>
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

impl EntityLinkRepository<DatabaseAccessSqlite> for EntityLinkRepositorySqlite<DatabaseAccessSqlite>
{
    fn insert(&self, database: &DatabaseAccessSqlite, source: Entity, target: Entity,
              relation: LinkRelation)
              -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO entity_link (source_type, source_id, target_type, target_id, relation, created_at) VALUES (?1, ?2, ?3, ?4, ?5, strftime('%s','now'))",
            params![source.entity_type, source.id, target.entity_type, target.id, relation.as_int()])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM entity_link WHERE id = ?1", [id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<EntityLinkData>
    {
        let entity_link = database.connection()
                                  .prepare("SELECT * FROM entity_link WHERE id = ?1")?
                                  .query_row([id], |row| Self::row_to_data(row))?;
        Ok(entity_link)
    }

    fn select(&self, database: &DatabaseAccessSqlite) -> Result<Vec<EntityLinkData>>
    {
        let mut entity_links = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM entity_link")?;

        #[rustfmt::skip]
        statement.query_map([], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |entity_link| entity_links.push(entity_link)));

        Ok(entity_links)
    }
}
