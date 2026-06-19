use anyhow::Result;
use manager_studio_common::topic::{TopicPriority, TopicStatus};

use crate::Database;

pub struct TopicData
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub status: TopicStatus,
    pub priority: TopicPriority,
    pub assign_member_id: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub trait TopicRepository<DB: Database>
{
    fn insert(&self, database: &DB, summary: &str) -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &TopicData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<TopicData>;
    fn select(&self, database: &DB) -> Result<Vec<TopicData>>;
}
