use anyhow::Result;
use manager_studio_common::data::MemberStatus;
use rusqlite::{Row, types::Value};

use crate::samples::{SampleCreateBuilder, SampleData, SamplePatch, SampleUpdateBuilder};

pub struct MemberData
{
    pub id: i64,
    pub name: String,
    pub role: String,
    pub status: MemberStatus,
    pub status_due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl SampleData for MemberData
{
    fn from_row(row: &Row) -> Result<Self>
    where
        Self: Sized,
    {
        let status: i64 = row.get(3)?;

        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            role: row.get(2)?,
            status: MemberStatus::from(status),
            status_due_date: row.get(4)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
        })
    }
}

pub struct MemberCreateBuilder
{
    pub name: String,
}

impl MemberCreateBuilder
{
    pub fn new(name: &str) -> Self
    {
        Self { name: name.to_string() }
    }
}

impl SampleCreateBuilder for MemberCreateBuilder
{
    fn crate_sql(&self) -> (&'static str, &'static str, Vec<Value>)
    {
        (
            "name, role, status, status_due_date, created_at, updated_at",
            "?1, ?2, ?3, ?4, strftime('%s','now'), strftime('%s','now')",
            vec![
                Value::Text(self.name.clone()),
                Value::Text("Team Member".to_string()),
                Value::Integer(MemberStatus::default().as_int()),
                Value::Null,
            ]
        )
    }
}

#[derive(Default)]
pub struct MemberUpdateBuilder
{
    pub name: Option<String>,
    pub role: Option<String>,
    pub status: Option<MemberStatus>,
    pub status_due_date: SamplePatch<i64>,
}

impl MemberUpdateBuilder
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn set_name(&mut self, name: &str) -> &mut Self
    {
        self.name = Some(name.to_string());
        self
    }

    pub fn set_role(&mut self, role: &str) -> &mut Self
    {
        self.role = Some(role.to_string());
        self
    }

    pub fn set_status(&mut self, status: MemberStatus) -> &mut Self
    {
        self.status = Some(status);
        self
    }

    pub fn set_status_due_date(&mut self, due_date: Option<i64>) -> &mut Self
    {
        self.status_due_date = match due_date
        {
            Some(due_date) => SamplePatch::set(due_date),
            None => SamplePatch::clear(),
        };
        self
    }
}

impl SampleUpdateBuilder for MemberUpdateBuilder
{
    fn update_sql(&self) -> Option<(String, Vec<Value>)>
    {
        let mut sql = String::new();
        let mut params = Vec::new();

        let mut updated = false;

        if let Some(name) = &self.name
        {
            sql.push_str(&format!("name = ?{}, ", params.len() + 1));
            params.push(Value::Text(name.clone()));
            updated = true;
        }

        if let Some(role) = &self.role
        {
            sql.push_str(&format!("role = ?{}, ", params.len() + 1));
            params.push(Value::Text(role.clone()));
            updated = true;
        }

        if let Some(status) = self.status
        {
            sql.push_str(&format!("status = ?{}, ", params.len() + 1));
            params.push(Value::Integer(status.as_int()));
            updated = true;
        }

        match self.status_due_date
        {
            SamplePatch::Set(status_due_date) =>
            {
                sql.push_str(&format!("status_due_date = ?{}, ", params.len() + 1));
                params.push(Value::Integer(status_due_date));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("status_due_date = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        if !updated
        {
            return None;
        }

        sql.push_str("updated_at = strftime('%s','now')");

        Some((sql, params))
    }
}