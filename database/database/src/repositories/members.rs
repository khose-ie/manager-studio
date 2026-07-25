use anyhow::Result;
use ontrack_studio_common::member::MemberData;

pub trait MemberRepository
{
    fn create(&self, name: &str, role: &str) -> Result<()>;
    fn remove(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, data: &MemberData) -> Result<()>;
    fn search(&self, id: i64) -> Result<MemberData>;
    fn list(&self) -> Result<Vec<MemberData>>;
}
