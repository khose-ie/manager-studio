use anyhow::Result;
use manager_studio_common::task::TaskStatus;

use crate::Database;

pub struct TaskData
{
    pub id: i64,
    pub parent_type: i64,
    pub parent_id: i64,
    pub summary: String,
    pub status: TaskStatus,
    pub assign_member_id: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub trait TaskRepository<DB: Database>
{
    fn insert(
        &self, database: &DB, parent_type: i64, parent_id: i64, summary: &str, assign_member_id: i64,
    ) -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &TaskData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<TaskData>;
    fn select(&self, database: &DB) -> Result<Vec<TaskData>>;
}