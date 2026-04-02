use rusqlite::types::{ToSqlOutput, Value};

pub enum SqlDataKind<'a>
{
    I64(i64),
    NoneableI64(Option<i64>),
    Text(&'a str),
    NoneableText(Option<&'a str>),
    None,
}

impl<'a> rusqlite::ToSql for SqlDataKind<'a>
{
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>>
    {
        match self
        {
            SqlDataKind::I64(v) => Ok(ToSqlOutput::Owned(Value::Integer(*v))),

            SqlDataKind::NoneableI64(v) => Ok(v
                .map(|i| ToSqlOutput::Owned(Value::Integer(i)))
                .unwrap_or(ToSqlOutput::Owned(Value::Null))),

            SqlDataKind::Text(v) => Ok(ToSqlOutput::Owned(Value::Text(v.to_string()))),

            SqlDataKind::NoneableText(v) => Ok(v
                .as_ref()
                .map(|s| ToSqlOutput::Owned(Value::Text(s.to_string())))
                .unwrap_or(ToSqlOutput::Owned(Value::Null))),

            SqlDataKind::None => Ok(ToSqlOutput::Owned(Value::Null)),
        }
    }
}

pub enum SqlQueryRelation
{
    And,
    Or,
}

pub enum SqlQueryComparation
{
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
}

impl SqlQueryComparation
{
    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            SqlQueryComparation::Equal => "=",
            SqlQueryComparation::NotEqual => "!=",
            SqlQueryComparation::GreaterThan => ">",
            SqlQueryComparation::LessThan => "<",
            SqlQueryComparation::GreaterOrEqual => ">=",
            SqlQueryComparation::LessOrEqual => "<=",
        }
    }
}
