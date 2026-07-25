use anyhow::Result;
use ontrack_studio_common::entity::{Entity, LinkRelation};

use crate::DatabaseAccess;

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

pub trait EntityLinkRepository<A: DatabaseAccess>
{
    fn insert(&self, database: &A, source: Entity, target: Entity, relation: LinkRelation)
              -> Result<()>;
    fn remove(&self, database: &A, id: i64) -> Result<()>;
    fn search(&self, database: &A, id: i64) -> Result<EntityLinkData>;
    fn select(&self, database: &A) -> Result<Vec<EntityLinkData>>;
}
