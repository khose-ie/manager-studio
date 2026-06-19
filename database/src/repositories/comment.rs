use anyhow::Result;

use crate::Database;

pub struct CommentData
{
    pub id: i64,
    pub entity_type: i64,
    pub entity_id: i64,
    pub content: String,
    pub author: i64,
    pub created_at: i64,
}

pub trait CommentRepository<DB: Database>
{
    fn insert(&self, database: &DB, entity_type: i64, entity_id: i64, content: &str, author: i64)
              -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &CommentData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<CommentData>;
    fn select(&self, database: &DB) -> Result<Vec<CommentData>>;
}
