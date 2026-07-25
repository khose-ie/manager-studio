use anyhow::Result;

use crate::DatabaseAccess;

pub struct ModuleData
{
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

pub trait ModuleRepository<A: DatabaseAccess>
{
    fn insert(&self, database: &A, name: &str) -> Result<()>;
    fn remove(&self, database: &A, id: i64) -> Result<()>;
    fn search(&self, database: &A, id: i64) -> Result<ModuleData>;
    fn select(&self, database: &A) -> Result<Vec<ModuleData>>;
}
