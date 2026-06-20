use anyhow::Result;
use ontrack_studio_database::{Database, DatabaseCache};
use rusqlite::{Connection, OpenFlags};

pub const INIT_SQL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/sql/core.sql"));
pub const INIT_VERSION_SQL: &str = r#"INSERT OR IGNORE INTO database_version (version, applied_at) VALUES (?1, strftime('%s','now'));"#;
pub const OPTIMIZE_SQL: &str = r#"PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA temp_store = MEMORY; PRAGMA cache_size = -20000;"#;

pub struct DatabaseSqlite
{
    connection: Connection,
    cache: DatabaseCacheSqlite,
}

impl DatabaseSqlite
{
    pub fn connection(&self) -> &Connection { &self.connection }
}

impl Database for DatabaseSqlite
{
    fn new(path: &str) -> Result<Self>
    {
        let connection = Connection::open_with_flags(path,
                                                     OpenFlags::SQLITE_OPEN_READ_WRITE
                                                     | OpenFlags::SQLITE_OPEN_CREATE
                                                     | OpenFlags::SQLITE_OPEN_FULL_MUTEX)?;
        connection.execute_batch(OPTIMIZE_SQL)?;

        let mut cache = DatabaseCacheSqlite::new();
        cache.initialize(&connection)?;

        Ok(Self { connection, cache })
    }

    fn initialize(&self, version: u32) -> Result<()>
    {
        self.connection.execute_batch(INIT_SQL)?;
        self.connection.execute(INIT_VERSION_SQL, [version as i64])?;
        Ok(())
    }

    fn database_version(&self) -> Result<String>
    {
        let mut statement =
            self.connection
                .prepare("SELECT version FROM database_version ORDER BY applied_at DESC LIMIT 1")?;
        let version: i64 = statement.query_row([], |row| row.get(0))?;

        Ok(version.to_string())
    }

    fn cache(&self) -> &dyn DatabaseCache { &self.cache }
}

pub struct DatabaseCacheSqlite {}

impl DatabaseCacheSqlite
{
    pub fn new() -> Self { Self {} }
    pub fn initialize(&mut self, connection: &Connection) -> Result<()> { Ok(()) }
}

impl DatabaseCache for DatabaseCacheSqlite {}
