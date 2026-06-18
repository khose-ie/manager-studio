mod template;

pub use template::SampleTemplate;

use anyhow::Result;
use rusqlite::types::Value;

#[derive(Default)]
pub enum SamplePatch<T>
{
    #[default]
    Unchanged,
    Set(T),
    Clear,
}

impl<T> SamplePatch<T>
{
    pub fn set(value: T) -> Self
    {
        Self::Set(value)
    }

    pub fn clear() -> Self
    {
        Self::Clear
    }

    pub fn is_changed(&self) -> bool
    {
        !matches!(self, Self::Unchanged)
    }
}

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
    fn update_sql(&self) -> Option<(String, Vec<Value>)>;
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

    fn identifier() -> &'static str
    {
        "id"
    }
}


