use anyhow::Result;
use ontrack_studio_database::DatabaseAccess;
use ontrack_studio_database::repositories::module::{ModuleData, ModuleRepository};
use rusqlite::Row;

use crate::access::DatabaseAccessSqlite;

pub struct ModuleRepositorySqlite<A: DatabaseAccess>
{
    _marker: std::marker::PhantomData<A>,
}

impl ModuleRepositorySqlite<DatabaseAccessSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<ModuleData, rusqlite::Error>
    {
        Ok(ModuleData { id: row.get("id")?,
                        name: row.get("name")?,
                        created_at: row.get("created_at")? })
    }
}

impl ModuleRepository<DatabaseAccessSqlite> for ModuleRepositorySqlite<DatabaseAccessSqlite>
{
    fn insert(&self, database: &DatabaseAccessSqlite, name: &str) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute("INSERT INTO module (name, created_at) VALUES (?1, strftime('%s','now'))",
                                       [name])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM module WHERE id = ?1", [id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<ModuleData>
    {
        let module = database.connection()
                             .prepare("SELECT * FROM module WHERE id = ?1")?
                             .query_row([id], |row| Self::row_to_data(row))?;
        Ok(module)
    }

    fn select(&self, database: &DatabaseAccessSqlite) -> Result<Vec<ModuleData>>
    {
        let mut modules = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM module")?;
        let module_iter = statement.query_map([], |row| Self::row_to_data(row))?;

        module_iter.for_each(|x| x.map_or((), |module| modules.push(module)));

        Ok(modules)
    }
}
