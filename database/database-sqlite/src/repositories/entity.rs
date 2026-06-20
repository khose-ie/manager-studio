use anyhow::Result;
use ontrack_studio_database::Database;
use ontrack_studio_database::repositories::entity::{EntityData, EntityRepository};
use rusqlite::{Row, params};

use crate::DatabaseSqlite;

pub struct EntitySqlite<DB: Database>
{
    _marker: std::marker::PhantomData<DB>,
}

impl EntitySqlite<DatabaseSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<EntityData, rusqlite::Error>
    {
        Ok(EntityData { id: row.get("id")?,
                        name: row.get("name")?,
                        created_at: row.get("created_at")? })
    }
}

impl EntityRepository<DatabaseSqlite> for EntitySqlite<DatabaseSqlite>
{
    fn insert(&self, database: &DatabaseSqlite, name: &str) -> Result<()>
    {
        database.connection().execute("INSERT INTO entity (name, created_at) VALUES (?1, \
                                        strftime('%s','now'))",
                                       [name])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM entity WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseSqlite, id: i64, data: &EntityData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection()
                .execute("UPDATE entity SET name = ?1 WHERE id = ?2", params![&data.name, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<EntityData>
    {
        let entity = database.connection()
                             .prepare("SELECT * FROM entity WHERE id = ?1")?
                             .query_row([id], |row| Self::row_to_data(row))?;
        Ok(entity)
    }
}
