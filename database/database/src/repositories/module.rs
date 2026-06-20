use anyhow::Result;

use crate::Database;

pub struct ModuleData
{
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

pub trait ModuleRepository<DB: Database>
{
    fn insert(&self, database: &DB, name: &str) -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<ModuleData>;
    fn select(&self, database: &DB) -> Result<Vec<ModuleData>>;
}
