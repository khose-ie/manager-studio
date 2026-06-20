use anyhow::Result;
use ontrack_studio_common::entity::{Entity, LinkRelation};

use crate::Database;

pub struct EntityLinkData
{
    pub id: i64,
    pub source_type: i64,
    pub source_id: i64,
    pub target_type: i64,
    pub target_id: i64,
    pub relation: LinkRelation,
    pub created_at: i64,
}

pub trait EntityLinkRepository<DB: Database>
{
    fn insert(&self, database: &DB, source: Entity, target: Entity, relation: LinkRelation)
              -> Result<()>;
    fn remove(&self, database: &DB, id: i64) -> Result<()>;
    fn search(&self, database: &DB, id: i64) -> Result<EntityLinkData>;
    fn select(&self, database: &DB) -> Result<Vec<EntityLinkData>>;
}
