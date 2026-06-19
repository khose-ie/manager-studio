use anyhow::Result;

pub trait Database
{
    fn new(path: &str) -> Result<Self>
        where Self: Sized;
    fn initialize(&self, version: u32) -> Result<()>;
    fn database_version(&self) -> Result<String>;
    fn cache(&self) -> &dyn DatabaseCache;
}

pub trait DatabaseCache
{
}


