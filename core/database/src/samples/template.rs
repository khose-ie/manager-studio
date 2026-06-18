use anyhow::Result;
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter};

use crate::Database;
use crate::samples::{SampleCreateBuilder, SampleData, SampleQueryBuilder, SampleTable, SampleUpdateBuilder};

pub struct SampleTemplate<T: SampleTable>
{
    _marker: std::marker::PhantomData<T>,
}

impl<T: SampleTable> SampleTemplate<T>
{
    pub fn create(database: &Database, create_builder: &T::CreateBuilder) -> Result<i64>
    {
        let (create_sql, create_sql_placeholders, params) = create_builder.crate_sql();

        let sql = format!("INSERT INTO {} ({}) VALUES ({})", T::name(), create_sql, create_sql_placeholders);

        database.connection().execute(&sql, params_from_iter(params.iter()))?;
        Ok(database.connection().last_insert_rowid())
    }

    pub fn remove(database: &Database, id: i64) -> Result<()>
    {
        let sql = format!("DELETE FROM {} WHERE {} = ?1", T::name(), T::identifier());

        database.connection().execute(&sql, params![id])?;
        Ok(())
    }

    pub fn search(database: &Database, id: i64) -> Result<Option<T::Data>>
    {
        let sql = format!("SELECT {} FROM {} WHERE {} = ?1", T::columns(), T::name(), T::identifier());

        let mut statements = database.connection().prepare(&sql)?;
        let mut rows = statements.query(params![id])?;

        let data = rows.next()?.map(|row| T::Data::from_row(row)).transpose()?;

        Ok(data)
    }

    pub fn update(database: &Database, id: i64, update_builder: T::UpdateBuilder) -> Result<()>
    {
        let Some((update_sql, mut params)) = update_builder.update_sql() else
        {
            return Ok(());
        };

        params.push(Value::Integer(id)); // Add the ID as the last parameter for the WHERE clause

        let sql = format!("UPDATE {} SET {} WHERE {} = ?{}", T::name(), update_sql, T::identifier(), params.len());

        database.connection().execute(&sql, params_from_iter(params.iter()))?;
        Ok(())
    }

    pub fn query(database: &Database, query_builder: T::QueryBuilder) -> Result<Vec<T::Data>>
    {
        let (query_sql, params) = query_builder.query_sql();
        let sql = if query_sql.is_empty()
        {
            format!("SELECT {} FROM {} WHERE 1=1", T::columns(), T::name())
        }
        else
        {
            format!("SELECT {} FROM {} WHERE 1=1 AND {}", T::columns(), T::name(), query_sql)
        };

        let mut statements = database.connection().prepare(&sql)?;
        let mut rows = statements.query(params_from_iter(params.iter()))?;

        let mut datas = Vec::new();

        while let Some(row) = rows.next()?
        {
            T::Data::from_row(row).map(|data| datas.push(data))?;
        }

        Ok(datas)
    }
}
