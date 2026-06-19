use anyhow::Result;

pub trait Database
{
    fn new(path: &str) -> Result<Self>
        where Self: Sized;
    fn initialize(&self, version: u32) -> Result<()>;
    fn database_version(&self) -> Result<String>;
    fn cache(&self) -> &dyn DatabaseCache;
}

pub trait DatabaseCache {}

static mut DATABASE_INSTANCE: Option<&dyn Database> = None;

pub fn set_database_instance(instance: &'static dyn Database)
{
    unsafe {
        DATABASE_INSTANCE = Some(instance);
    }
}

pub fn database() -> &'static dyn Database
{
    unsafe {
        match DATABASE_INSTANCE
        {
            Some(instance) => instance,
            None => panic!("Database instance is not set"),
        }
    }
}
