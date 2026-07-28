// pub mod access;
pub mod repositories;

use std::sync::OnceLock;

use anyhow::{Result, anyhow};

pub trait Database: Send + Sync
{
    fn new(address: &str, username: &str, password: &str) -> Result<Self>
        where Self: Sized;

    fn initialize(&self, version: &DatabaseVersion) -> Result<DatabaseVersion>;

    fn version(&self) -> Result<DatabaseVersion>;

    fn members(&self) -> &dyn repositories::MemberRepo;
    fn tasks(&self) -> &dyn repositories::TaskRepo;
    fn task_comments(&self) -> &dyn repositories::TaskCommentRepo;
    fn task_actions(&self) -> &dyn repositories::TaskActionRepo;
    fn task_activities(&self) -> &dyn repositories::TaskActivityRepo;
}

pub struct DatabaseVersion
{
    main: i64,
    minor: i64,
}

impl DatabaseVersion
{
    pub const fn new(main: i64, minor: i64) -> Self { Self { main, minor } }
    pub fn main(&self) -> i64 { self.main }
    pub fn minor(&self) -> i64 { self.minor }

    pub fn acceptable_with(&self, version: &DatabaseVersion) -> bool
    {
        self.main == version.main && self.minor <= version.minor
    }
}

impl ToString for DatabaseVersion
{
    fn to_string(&self) -> String { format!("{}.{}", self.main, self.minor) }
}


static DATABASE: OnceLock<Box<dyn Database>> = OnceLock::new();

pub fn set_database(database: Box<dyn Database>) -> Result<()>
{
    DATABASE.set(database).map_err(|_| anyhow::anyhow!("Set global database instance failure!"))
}

pub fn database() -> Result<&'static Box<dyn Database>>
{
    DATABASE.get().ok_or_else(|| anyhow!("Database not initialized!"))
}
