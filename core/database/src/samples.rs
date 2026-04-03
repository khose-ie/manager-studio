mod template;

use anyhow::Result;
use rusqlite::types::Value;

pub mod task;

pub trait SampleData
{
    fn from_row(row: &rusqlite::Row) -> Result<Self>
    where
        Self: Sized;
}

pub trait SampleCreateBuilder
{
    fn crate_sql(&self) -> (&'static str, &'static str, Vec<Value>);
}

pub trait SampleUpdateBuilder
{
    fn update_sql(&self) -> (String, Vec<Value>);
}

pub trait SampleQueryBuilder
{
    fn query_sql(&self) -> (String, Vec<Value>);
}

pub trait SampleTable
{
    type Data: SampleData;
    type CreateBuilder: SampleCreateBuilder;
    type UpdateBuilder: SampleUpdateBuilder;
    type QueryBuilder: SampleQueryBuilder;

    fn name() -> &'static str;
    fn columns() -> &'static str;

    fn column_id() -> &'static str
    {
        "id"
    }
}


