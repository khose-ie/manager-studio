use anyhow::Result;

use crate::Database;

pub struct MemberData
{
    pub id: i64,
    pub name: String,
    pub role: String,
    pub active: bool,
    pub active_due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

pub trait MemberRepository<DB: Database>
{
    fn initialize(&self, database: &DB) -> Result<()>
    {
        self.insert(database, "Me", "PM")?;
        Ok(())
    }

    fn insert(&self, database: &DB, name: &str, role: &str) -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &MemberData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<MemberData>;
    fn select(&self, database: &DB) -> Result<Vec<MemberData>>;
}
