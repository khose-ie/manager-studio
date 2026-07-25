use anyhow::Result;

use crate::DatabaseAccess;

pub struct EntityData
{
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

pub trait EntityRepository<A: DatabaseAccess>
{
    fn initialize(&self, database: &A) -> Result<()>
    {
        self.insert(database, "topic")?;
        Ok(())
    }

    fn insert(&self, database: &A, name: &str) -> Result<()>;
    fn remove(&self, database: &A, id: i64) -> Result<()>;
    fn update(&self, database: &A, id: i64, data: &EntityData) -> Result<()>;
    fn search(&self, database: &A, id: i64) -> Result<EntityData>;
}
