use anyhow::Result;
use rusqlite::{Connection, OpenFlags};

const OPTIMIZE_SQL: &str = r#"PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA temp_store = MEMORY; PRAGMA cache_size = -20000;"#;

pub struct DatabaseAccessSqlite
{
    connection: Connection,
    // cache: DatabaseCacheSqlite,
}

impl DatabaseAccessSqlite
{
    fn new(path: &str) -> Result<Self>
    {
        let connection = Connection::open_with_flags(path,
                                                     OpenFlags::SQLITE_OPEN_READ_WRITE
                                                     | OpenFlags::SQLITE_OPEN_CREATE
                                                     | OpenFlags::SQLITE_OPEN_FULL_MUTEX)?;
        connection.execute_batch(OPTIMIZE_SQL)?;

        Ok(Self { connection })
    }

    pub fn connection(&self) -> &Connection { &self.connection }
}
