use anyhow::Result;
use rusqlite::{Connection, OpenFlags};

pub const INIT_SQL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/database.sql"));

pub struct Database
{
    connection: Connection,
}

impl Database
{
    pub fn new(path: &str) -> Result<Self>
    {
        let connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_FULL_MUTEX,
        )?;

        connection.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA temp_store = MEMORY;
            PRAGMA cache_size = -20000;
            "#,
        )?;

        Ok(Self { connection })
    }

    pub fn connection(&self) -> &Connection
    {
        &self.connection
    }

    pub fn initialize(&self) -> Result<()>
    {
        self.connection.execute_batch(INIT_SQL)?;
        self.connection.execute(
            "INSERT OR IGNORE INTO database_version (version, applied_at) VALUES (1, strftime('%s','now'))",
            [],
        )?;
        Ok(())
    }
}
