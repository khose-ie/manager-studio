// mod access;

pub mod repositories;

use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_database::repositories::{MemberRepo, TaskActionRepo, TaskActivityRepo, TaskCommentRepo, TaskRepo};
use ontrack_studio_database::{Database, DatabaseVersion};
use rusqlite::{Connection, OpenFlags};

use crate::repositories::{MemberRepoSqlite, TaskActivityRepoSqlite, TaskRepoSqlite};

const INIT_SQL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/sql/core.sql"));
const OPTIMIZE_SQL: &str = r#"PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA temp_store = MEMORY; PRAGMA cache_size = -20000;"#;

pub struct DatabaseSqlite
{
    connection: Arc<Mutex<Connection>>,

    members: MemberRepoSqlite,

    tasks: TaskRepoSqlite,

    task_activities: TaskActivityRepoSqlite,
}

impl Database for DatabaseSqlite
{
    fn new(address: &str, _: &str, _: &str) -> Result<Self>
        where Self: Sized
    {
        let connection = Connection::open_with_flags(address,
                                                     OpenFlags::SQLITE_OPEN_READ_WRITE
                                                     | OpenFlags::SQLITE_OPEN_CREATE
                                                     | OpenFlags::SQLITE_OPEN_FULL_MUTEX)?;
        connection.execute_batch(OPTIMIZE_SQL)?;

        let connection = Arc::new(Mutex::new(connection));

        Ok(Self { connection: Arc::clone(&connection),
                  members: MemberRepoSqlite::new(Arc::clone(&connection)),
                  tasks: TaskRepoSqlite::new(Arc::clone(&connection)),
                  task_activities: TaskActivityRepoSqlite::new(Arc::clone(&connection)) })
    }

    fn initialize(&self, version: &DatabaseVersion) -> Result<DatabaseVersion>
    {
        let version = DatabaseVersion::new(version.main(), version.minor());

        self.connection.lock().map_err(|_| anyhow!("Database lock failure!"))?.execute_batch(INIT_SQL)?;
        self.connection.lock().map_err(|_| anyhow!("Database lock failure!"))?.execute("INSERT OR IGNORE INTO \
                                                                                         database_version (main, \
                                                                                         minor, applied_at) VALUES \
                                                                                         (?1, ?2, strftime('%s','\
                                                                                         now'));",
                                                                                        [version.main(),
                                                                                         version.minor()])?;
        Ok(version)
    }

    #[rustfmt::skip]
    fn version(&self) -> Result<DatabaseVersion>
    {
        self.connection
            .lock()
            .map_err(|_| anyhow!("Database lock failure!"))?
            .prepare("SELECT main, minor FROM database_version ORDER BY applied_at DESC LIMIT 1")?
            .query_row([], |row| Ok(DatabaseVersion::new(row.get("main")?, row.get("minor")?)))
            .map_err(|x| anyhow::anyhow!("Failed to get database version: {}", x))
    }

    fn members(&self) -> &dyn MemberRepo { &self.members }

    fn tasks(&self) -> &dyn TaskRepo { &self.tasks }

    fn task_comments(&self) -> &dyn TaskCommentRepo { todo!() }

    fn task_actions(&self) -> &dyn TaskActionRepo { todo!() }

    fn task_activities(&self) -> &dyn TaskActivityRepo { &self.task_activities }
}
