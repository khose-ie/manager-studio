// mod actions;
// mod comment;
// mod entity;
// mod entity_link;
// mod module;

use anyhow::Result;
use ontrack_studio_common::task::TaskData;
use ontrack_studio_common::member::MemberData;

pub trait TaskRepository
{
    fn create(&self, summary: &str) -> Result<()>;
    fn remove(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, data: &TaskData) -> Result<()>;
    fn search(&self, id: i64) -> Result<TaskData>;
    fn list(&self) -> Result<Vec<TaskData>>;
}

pub trait MemberRepository
{
    fn create(&self, name: &str, role: &str) -> Result<()>;
    fn remove(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, data: &MemberData) -> Result<()>;
    fn search(&self, id: i64) -> Result<MemberData>;
    fn list(&self) -> Result<Vec<MemberData>>;
}
