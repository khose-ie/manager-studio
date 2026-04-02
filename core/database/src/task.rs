use std::str::FromStr;

use manager_studio_common::{TaskPriority, TaskStatus};

use anyhow::Result;
use rusqlite::params;
use rusqlite::params_from_iter;

use crate::Database;
use crate::common::{SqlDataKind, SqlQueryComparation, SqlQueryRelation};

pub struct TaskSample
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub assign_member_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TaskSample
{
    pub fn create(database: &Database, summary: &str) -> Result<i64>
    {
        database.connection.execute(
            "INSERT INTO task (summary, status, priority, created_at, updated_at) VALUES (?1, ?2, ?3, strftime('%s','now'), strftime('%s','now'))",
            params![summary, TaskStatus::initial_value(), TaskPriority::initial_value()],
        )?;
        Ok(database.connection.last_insert_rowid())
    }

    pub fn delete(database: &Database, task_id: i64) -> Result<()>
    {
        database.connection.execute("DELETE FROM task WHERE id = ?1", params![task_id])?;
        Ok(())
    }

    pub fn search(database: &Database, task_id: i64) -> Result<Option<Self>>
    {
        let mut stmt = database.connection.prepare("SELECT id, summary, description, status, priority, assign_member_id, created_at, updated_at FROM task WHERE id = ?1")?;
        let mut rows = stmt.query(params![task_id])?;

        if let Some(row) = rows.next()?
        {
            let status: String = row.get(3)?;
            let priority: String = row.get(4)?;

            Ok(Some(Self {
                id: row.get(0)?,
                summary: row.get(1)?,
                description: row.get(2)?,
                status: TaskStatus::from_str(status.as_str())?,
                priority: TaskPriority::from_str(priority.as_str())?,
                assign_member_id: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            }))
        }
        else
        {
            Ok(None)
        }
    }

    pub fn update(database: &Database, task_id: i64, update: TaskSampleUpdateBuilder)
    -> Result<()>
    {
        let mut params: Vec<SqlDataKind> = Vec::new();
        let mut query = "UPDATE task SET".to_string();

        if let Some(summary) = update.summary
        {
            params.push(SqlDataKind::Text(summary));
            query.push_str(&format!(" summary = ?{},", params.len()));
        }

        if let Some(description) = update.description
        {
            params.push(SqlDataKind::NoneableText(description));
            query.push_str(&format!(" description = ?{},", params.len()));
        }

        if let Some(status) = update.status
        {
            params.push(SqlDataKind::Text(status.as_str()));
            query.push_str(&format!(" status = ?{},", params.len()));
        }

        if let Some(priority) = update.priority
        {
            params.push(SqlDataKind::Text(priority.as_str()));
            query.push_str(&format!(" priority = ?{},", params.len()));
        }

        if let Some(member_id) = update.assign_member_id
        {
            params.push(SqlDataKind::NoneableI64(member_id));
            query.push_str(&format!(" assign_member_id = ?{},", params.len()));
        }

        params.push(SqlDataKind::I64(task_id));
        query.push_str(&format!(" updated_at = strftime('%s','now') WHERE id = ?{}", params.len()));

        database.connection.execute(&query, params_from_iter(params.iter()))?;
        Ok(())
    }

    pub fn query(database: &Database, condition: TaskSampleQueryBuilder) -> Result<Vec<Self>>
    {
        let (query, params) = condition.build();
        let mut stmt = database.connection.prepare(&query)?;
        let mut rows = stmt.query(params_from_iter(params.iter()))?;
        let mut tasks = Vec::new();

        while let Some(row) = rows.next()?
        {
            let status: String = row.get(3)?;
            let priority: String = row.get(4)?;

            tasks.push(Self {
                id: row.get(0)?,
                summary: row.get(1)?,
                description: row.get(2)?,
                status: TaskStatus::from_str(status.as_str())?,
                priority: TaskPriority::from_str(priority.as_str())?,
                assign_member_id: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            });
        }
        Ok(tasks)
    }
}

#[derive(Default)]
pub struct TaskSampleUpdateBuilder<'a>
{
    pub summary: Option<&'a str>,
    pub description: Option<Option<&'a str>>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub assign_member_id: Option<Option<i64>>,
}

impl<'a> TaskSampleUpdateBuilder<'a>
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn set_summary(mut self, summary: &'a str) -> Self
    {
        self.summary = Some(summary);
        self
    }

    pub fn set_description(mut self, description: Option<&'a str>) -> Self
    {
        self.description = Some(description);
        self
    }

    pub fn set_status(mut self, status: TaskStatus) -> Self
    {
        self.status = Some(status);
        self
    }

    pub fn set_priority(mut self, priority: TaskPriority) -> Self
    {
        self.priority = Some(priority);
        self
    }

    pub fn set_assign_member_id(mut self, member_id: Option<i64>) -> Self
    {
        self.assign_member_id = Some(member_id);
        self
    }
}

pub enum TaskSampleCondition
{
    Status(TaskStatus),
    Priority(TaskPriority),
    Assign(i64),
    CreatedAt(i64),
    UpdatedAt(i64),
}

pub struct TaskSampleQueryBuilder
{
    conditions: Vec<(SqlQueryRelation, SqlQueryComparation, TaskSampleCondition)>,
}

impl TaskSampleQueryBuilder
{
    pub fn new() -> Self
    {
        Self { conditions: Vec::new() }
    }

    pub fn push_condition(
        mut self, relation: SqlQueryRelation, comparation: SqlQueryComparation,
        condition: TaskSampleCondition,
    ) -> Self
    {
        self.conditions.push((relation, comparation, condition));
        self
    }

    pub fn build<'a>(&self) -> (String, Vec<SqlDataKind<'a>>)
    {
        let mut params = Vec::new();
        let mut query = "SELECT id, summary, description, status, priority, assign_member_id, created_at, updated_at FROM task WHERE 1=1".to_string();

        for (relationship, comparation, condition) in &self.conditions
        {
            match relationship
            {
                SqlQueryRelation::And => query.push_str(" AND"),
                SqlQueryRelation::Or => query.push_str(" OR"),
            }

            match condition
            {
                TaskSampleCondition::Status(s) =>
                {
                    params.push(SqlDataKind::Text(s.as_str()));
                    query.push_str(&format!(" status {} ?", comparation.as_str()));
                }
                TaskSampleCondition::Priority(p) =>
                {
                    params.push(SqlDataKind::Text(p.as_str()));
                    query.push_str(&format!(" priority {} ?", comparation.as_str()));
                }
                TaskSampleCondition::Assign(id) =>
                {
                    params.push(SqlDataKind::I64(*id));
                    query.push_str(&format!(" assign_member_id {} ?", comparation.as_str()));
                }
                TaskSampleCondition::CreatedAt(v) =>
                {
                    params.push(SqlDataKind::I64(*v));
                    query.push_str(&format!(" created_at {} ?", comparation.as_str()));
                }
                TaskSampleCondition::UpdatedAt(v) =>
                {
                    params.push(SqlDataKind::I64(*v));
                    query.push_str(&format!(" updated_at {} ?", comparation.as_str()));
                }
            }
        }

        (query, params)
    }
}
