use anyhow::Result;
use ontrack_studio_common::entity::Entity;

use crate::DatabaseAccess;

pub struct ActionData
{
    pub id: i64,
    pub summary: String,
    pub assign_member_id: i64,
    pub status: i64,
    pub due_date: i64,
    pub entity_id: i64,
    pub entity_type: String,
    pub comment_id: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub trait ActionRepository<A: DatabaseAccess>
{
    fn insert(&self, database: &A, entity: Entity, comment_id: i64, summary: &str,
              assign_member_id: i64)
              -> Result<()>;
    fn remove(&self, database: &A, id: i64) -> Result<()>;
    fn update(&self, database: &A, id: i64, data: &ActionData) -> Result<()>;
    fn search(&self, database: &A, id: i64) -> Result<ActionData>;
    fn select(&self, database: &A) -> Result<Vec<ActionData>>;
    fn select_by_entity(&self, database: &A, entity: Entity) -> Result<Vec<ActionData>>;
    fn select_by_comment(&self, database: &A, comment_id: i64) -> Result<Vec<ActionData>>;
    fn select_by_assigned_member(&self, database: &A, assign_member_id: i64)
                                 -> Result<Vec<ActionData>>;
    fn select_open(&self, database: &A) -> Result<Vec<ActionData>>;
    fn select_open_by_entity(&self, database: &A, entity: Entity) -> Result<Vec<ActionData>>;
    fn select_open_by_assigned_member(&self, database: &A, assign_member_id: i64)
                                      -> Result<Vec<ActionData>>;
    fn select_closed(&self, database: &A) -> Result<Vec<ActionData>>;
}
