use anyhow::Result;
use manager_studio_common::entity::Entity;
use manager_studio_common::task::TaskStatus;

use crate::Database;
use crate::repositories::comment;

pub struct TaskData
{
    pub id: i64,
    pub entity_type: i64,
    pub entity_id: i64,
    pub comment_id: i64,
    pub summary: String,
    pub status: TaskStatus,
    pub due_date: i64,
    pub assign_member_id: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub trait TaskRepository<DB: Database>
{
    fn insert(&self, database: &DB, entity: Entity, comment_id: i64, summary: &str,
              assign_member_id: i64)
              -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn update(&self, database: &DB, id: i64, data: &TaskData) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<TaskData>;
    fn select(&self, database: &DB) -> Result<Vec<TaskData>>;
    fn select_by_entity(&self, database: &DB, entity: Entity) -> Result<Vec<TaskData>>;
    fn select_by_comment(&self, database: &DB, comment_id: i64) -> Result<Vec<TaskData>>;
    fn select_by_assigned_member(&self, database: &DB, assign_member_id: i64)
                                 -> Result<Vec<TaskData>>;
    fn select_open(&self, database: &DB) -> Result<Vec<TaskData>>;
    fn select_open_by_entity(&self, database: &DB, entity: Entity) -> Result<Vec<TaskData>>;
    fn select_open_by_assigned_member(&self, database: &DB, assign_member_id: i64)
                                      -> Result<Vec<TaskData>>;
    fn select_closed(&self, database: &DB) -> Result<Vec<TaskData>>;
}
