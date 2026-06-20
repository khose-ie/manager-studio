use anyhow::Result;
use manager_studio_database::Database;
use manager_studio_database::repositories::module::{ModuleData, ModuleRepository};
use rusqlite::Row;

use crate::DatabaseSqlite;

pub struct ModuleSqlite<DB: Database>
{
    _marker: std::marker::PhantomData<DB>,
}

impl ModuleSqlite<DatabaseSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<ModuleData, rusqlite::Error>
    {
        Ok(ModuleData { id: row.get("id")?,
                        name: row.get("name")?,
                        created_at: row.get("created_at")? })
    }
}

impl ModuleRepository<DatabaseSqlite> for ModuleSqlite<DatabaseSqlite>
{
    fn insert(&self, database: &DatabaseSqlite, name: &str) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute("INSERT INTO module (name, created_at) VALUES (?1, strftime('%s','now'))",
                                       [name])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM module WHERE id = ?1", [id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> Result<ModuleData>
    {
        let module = database.connection()
                             .prepare("SELECT * FROM module WHERE id = ?1")?
                             .query_row([id], |row| Self::row_to_data(row))?;
        Ok(module)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<ModuleData>>
    {
        let mut modules = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM module")?;
        let module_iter = statement.query_map([], |row| Self::row_to_data(row))?;

        module_iter.for_each(|x| x.map_or((), |module| modules.push(module)));

        Ok(modules)
    }
}
