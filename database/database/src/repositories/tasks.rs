use anyhow::Result;
use ontrack_studio_common::task::{TaskPriority};

use crate::Database;

pub struct TaskData
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub assign_member_id: i64,
    pub priority: i64,
    pub status: i64,
    pub due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

pub trait TaskRepository<DB: Database>
{
    fn insert(&self, database: &DB, summary: &str) -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &TaskData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<TaskData>;
    fn select(&self, database: &DB) -> Result<Vec<TaskData>>;
    fn select_by_assigned_member(&self, database: &DB, assign_member_id: i64)
                                 -> Result<Vec<TaskData>>;
    fn select_open(&self, database: &DB) -> Result<Vec<TaskData>>;
    fn select_open_by_priority(&self, database: &DB, priority: TaskPriority)
                               -> Result<Vec<TaskData>>;
    fn select_open_by_assigned_member(&self, database: &DB, assign_member_id: i64)
                                      -> Result<Vec<TaskData>>;
    fn select_closed(&self, database: &DB) -> Result<Vec<TaskData>>;
}
