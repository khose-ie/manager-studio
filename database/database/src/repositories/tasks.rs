use anyhow::Result;
use ontrack_studio_common::task::TaskData;

pub trait TaskRepository
{
    fn create(&self, summary: &str) -> Result<()>;
    fn remove(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, data: &TaskData) -> Result<()>;
    fn search(&self, id: i64) -> Result<TaskData>;
    fn list(&self) -> Result<Vec<TaskData>>;
}
