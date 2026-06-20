use anyhow::Result;

use crate::Database;

pub struct EntityData
{
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

pub trait EntityRepository<DB: Database>
{
    fn initialize(&self, database: &DB) -> Result<()>
    {
        self.insert(database, "topic")?;
        Ok(())
    }

    fn insert(&self, database: &DB, name: &str) -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &EntityData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<EntityData>;
}
