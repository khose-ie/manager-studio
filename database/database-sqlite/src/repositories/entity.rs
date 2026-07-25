use anyhow::Result;
use ontrack_studio_database::DatabaseAccess;
use ontrack_studio_database::repositories::entity::{EntityData, EntityRepository};
use rusqlite::{Row, params};

use crate::access::DatabaseAccessSqlite;

pub struct EntityRepositorySqlite<A: DatabaseAccess>
{
    _marker: std::marker::PhantomData<A>,
}

impl EntityRepositorySqlite<DatabaseAccessSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<EntityData, rusqlite::Error>
    {
        Ok(EntityData { id: row.get("id")?,
                        name: row.get("name")?,
                        created_at: row.get("created_at")? })
    }
}

impl EntityRepository<DatabaseAccessSqlite> for EntityRepositorySqlite<DatabaseAccessSqlite>
{
    fn insert(&self, database: &DatabaseAccessSqlite, name: &str) -> Result<()>
    {
        database.connection().execute("INSERT INTO entity (name, created_at) VALUES (?1, \
                                        strftime('%s','now'))",
                                       [name])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM entity WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseAccessSqlite, id: i64, data: &EntityData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection()
                .execute("UPDATE entity SET name = ?1 WHERE id = ?2", params![&data.name, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<EntityData>
    {
        let entity = database.connection()
                             .prepare("SELECT * FROM entity WHERE id = ?1")?
                             .query_row([id], |row| Self::row_to_data(row))?;
        Ok(entity)
    }
}
