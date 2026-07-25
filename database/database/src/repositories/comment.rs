use anyhow::Result;

use crate::DatabaseAccess;

pub struct CommentData
{
    pub id: i64,
    pub entity_type: i64,
    pub entity_id: i64,
    pub content: String,
    pub author: i64,
    pub created_at: i64,
}

pub trait CommentRepository<A: DatabaseAccess>
{
    fn insert(&self, database: &A, entity_type: i64, entity_id: i64, content: &str, author: i64)
              -> Result<()>;
    fn remove(&self, database: &A, id: i64) -> Result<()>;
    fn update(&self, database: &A, id: i64, data: &CommentData) -> Result<()>;
    fn search(&self, database: &A, id: i64) -> Result<CommentData>;
    fn select(&self, database: &A) -> Result<Vec<CommentData>>;
}
