use anyhow::Result;
use manager_studio_common::data::{TaskPriority, TaskStatus};
use rusqlite::types::Value;
use rusqlite::{Row, params, params_from_iter};

use crate::common::SqlComparation;
use crate::samples::SamplePatch;
use crate::Database;

const TASK_TABLE: &str = "task";
const TASK_COLUMNS: &str = "id, summary, description, status, priority, assign_member_id, created_at, updated_at";

pub struct TaskRow
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: Option<TaskPriority>,
    pub assign_member_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TaskRow
{
    fn from_row(row: &Row) -> Result<Self>
    {
        let status: i64 = row.get(3)?;
        let priority: Option<i64> = row.get(4)?;

        Ok(Self {
            id: row.get(0)?,
            summary: row.get(1)?,
            description: row.get(2)?,
            status: TaskStatus::from(status),
            priority: priority.map(TaskPriority::from),
            assign_member_id: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        })
    }
}

pub struct TaskCreate
{
    pub summary: String,
}

impl TaskCreate
{
    pub fn new(summary: &str) -> Self
    {
        Self { summary: summary.to_string() }
    }
}

#[derive(Default)]
pub struct TaskPatch
{
    pub summary: Option<String>,
    pub description: SamplePatch<String>,
    pub status: Option<TaskStatus>,
    pub priority: SamplePatch<TaskPriority>,
    pub assign_member_id: SamplePatch<i64>,
}

impl TaskPatch
{
    fn update_sql(&self) -> Option<(String, Vec<Value>)>
    {
        let mut sql = String::new();
        let mut params = Vec::new();
        let mut updated = false;

        if let Some(summary) = &self.summary
        {
            sql.push_str(&format!("summary = ?{}, ", params.len() + 1));
            params.push(Value::Text(summary.clone()));
            updated = true;
        }

        match &self.description
        {
            SamplePatch::Set(description) =>
            {
                sql.push_str(&format!("description = ?{}, ", params.len() + 1));
                params.push(Value::Text(description.clone()));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("description = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        if let Some(status) = self.status
        {
            sql.push_str(&format!("status = ?{}, ", params.len() + 1));
            params.push(Value::Integer(status.as_int()));
            updated = true;
        }

        match self.priority
        {
            SamplePatch::Set(priority) =>
            {
                sql.push_str(&format!("priority = ?{}, ", params.len() + 1));
                params.push(Value::Integer(priority.as_int()));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("priority = ?{}, ", params.len() + 1));
                params.push(Value::Null);
                updated = true;
            }
            SamplePatch::Unchanged => {}
        }

        match self.assign_member_id
        {
            SamplePatch::Set(assign_member_id) =>
            {
                sql.push_str(&format!("assign_member_id = ?{}, ", params.len() + 1));
                params.push(Value::Integer(assign_member_id));
                updated = true;
            }
            SamplePatch::Clear =>
            {
                sql.push_str(&format!("assign_member_id = ?{}, ", params.len() + 1));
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

pub struct TaskComparison<T>
{
    pub operator: SqlComparation,
    pub value: T,
}

impl<T> TaskComparison<T>
{
    pub fn new(operator: SqlComparation, value: T) -> Self
    {
        Self { operator, value }
    }
}

#[derive(Default)]
pub struct TaskFilter
{
    pub status: Option<TaskComparison<TaskStatus>>,
    pub priority: Option<TaskComparison<TaskPriority>>,
    pub assign_member_id: Option<TaskComparison<i64>>,
    pub created_at: Option<TaskComparison<i64>>,
    pub updated_at: Option<TaskComparison<i64>>,
}

impl TaskFilter
{
    fn query_sql(&self) -> (String, Vec<Value>)
    {
        let mut clauses = Vec::new();
        let mut params = Vec::new();

        if let Some(status) = &self.status
        {
            clauses.push(format!("status {} ?{}", status.operator.as_str(), params.len() + 1));
            params.push(Value::Integer(status.value.as_int()));
        }

        if let Some(priority) = &self.priority
        {
            clauses.push(format!("priority {} ?{}", priority.operator.as_str(), params.len() + 1));
            params.push(Value::Integer(priority.value.as_int()));
        }

        if let Some(assign_member_id) = &self.assign_member_id
        {
            clauses.push(format!(
                "assign_member_id {} ?{}",
                assign_member_id.operator.as_str(),
                params.len() + 1
            ));
            params.push(Value::Integer(assign_member_id.value));
        }

        if let Some(created_at) = &self.created_at
        {
            clauses.push(format!("created_at {} ?{}", created_at.operator.as_str(), params.len() + 1));
            params.push(Value::Integer(created_at.value));
        }

        if let Some(updated_at) = &self.updated_at
        {
            clauses.push(format!("updated_at {} ?{}", updated_at.operator.as_str(), params.len() + 1));
            params.push(Value::Integer(updated_at.value));
        }

        (clauses.join(" AND "), params)
    }
}

pub struct TaskRepository;

impl TaskRepository
{
    pub fn create(database: &Database, create: &TaskCreate) -> Result<i64>
    {
        let sql = format!(
            "INSERT INTO {} (summary, status, created_at, updated_at) VALUES (?1, ?2, strftime('%s','now'), strftime('%s','now'))",
            TASK_TABLE,
        );

        database.connection().execute(
            &sql,
            params![create.summary, TaskStatus::default().as_int()],
        )?;

        Ok(database.connection().last_insert_rowid())
    }

    pub fn find(database: &Database, id: i64) -> Result<Option<TaskRow>>
    {
        let sql = format!("SELECT {} FROM {} WHERE id = ?1", TASK_COLUMNS, TASK_TABLE);

        let mut statements = database.connection().prepare(&sql)?;
        let mut rows = statements.query(params![id])?;

        rows.next()?.map(TaskRow::from_row).transpose()
    }

    pub fn update(database: &Database, id: i64, patch: &TaskPatch) -> Result<()>
    {
        let Some((update_sql, mut params)) = patch.update_sql() else
        {
            return Ok(());
        };

        params.push(Value::Integer(id));

        let sql = format!("UPDATE {} SET {} WHERE id = ?{}", TASK_TABLE, update_sql, params.len());

        database.connection().execute(&sql, params_from_iter(params.iter()))?;
        Ok(())
    }

    pub fn query(database: &Database, filter: &TaskFilter) -> Result<Vec<TaskRow>>
    {
        let (where_sql, params) = filter.query_sql();
        let sql = if where_sql.is_empty()
        {
            format!("SELECT {} FROM {}", TASK_COLUMNS, TASK_TABLE)
        }
        else
        {
            format!("SELECT {} FROM {} WHERE {}", TASK_COLUMNS, TASK_TABLE, where_sql)
        };

        let mut statements = database.connection().prepare(&sql)?;
        let mut rows = statements.query(params_from_iter(params.iter()))?;
        let mut tasks = Vec::new();

        while let Some(row) = rows.next()?
        {
            tasks.push(TaskRow::from_row(row)?);
        }

        Ok(tasks)
    }

    pub fn remove(database: &Database, id: i64) -> Result<()>
    {
        let sql = format!("DELETE FROM {} WHERE id = ?1", TASK_TABLE);
        database.connection().execute(&sql, params![id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::utest::{insert_member, setup_database};

    #[test]
    fn task_repository_supports_create_search_update_query_and_remove()
    {
        let database = setup_database("task_repository");
        let member_id = insert_member(&database, "Alice");

        let task_id = TaskRepository::create(&database, &TaskCreate::new("Write unit test"))
            .expect("should create task");

        let created_task = TaskRepository::find(&database, task_id)
            .expect("search should succeed")
            .expect("created task should exist");

        assert_eq!(created_task.id, task_id);
        assert_eq!(created_task.summary, "Write unit test");
        assert!(created_task.description.is_none());
        assert_eq!(created_task.status.as_int(), TaskStatus::New.as_int());
        assert!(created_task.priority.is_none());
        assert!(created_task.assign_member_id.is_none());
        assert!(created_task.created_at > 0);
        assert_eq!(created_task.created_at, created_task.updated_at);

        TaskRepository::update(
            &database,
            task_id,
            &TaskPatch {
                summary: Some("Ship task repository tests".to_string()),
                description: SamplePatch::set("Cover CRUD operations".to_string()),
                status: Some(TaskStatus::Done),
                priority: SamplePatch::set(TaskPriority::High),
                assign_member_id: SamplePatch::set(member_id),
            },
        )
        .expect("should update task");

        let updated_task = TaskRepository::find(&database, task_id)
            .expect("search after update should succeed")
            .expect("updated task should exist");

        assert_eq!(updated_task.summary, "Ship task repository tests");
        assert_eq!(updated_task.description.as_deref(), Some("Cover CRUD operations"));
        assert_eq!(updated_task.status.as_int(), TaskStatus::Done.as_int());
        assert_eq!(
            updated_task.priority.map(|priority| priority.as_int()),
            Some(TaskPriority::High.as_int())
        );
        assert_eq!(updated_task.assign_member_id, Some(member_id));
        assert!(updated_task.updated_at >= updated_task.created_at);

        let second_task_id = TaskRepository::create(&database, &TaskCreate::new("Keep backlog item"))
            .expect("should create second task");

        TaskRepository::update(
            &database,
            second_task_id,
            &TaskPatch {
                status: Some(TaskStatus::InProgress),
                priority: SamplePatch::set(TaskPriority::Low),
                ..Default::default()
            },
        )
        .expect("should update second task");

        let queried_tasks = TaskRepository::query(
            &database,
            &TaskFilter {
                status: Some(TaskComparison::new(SqlComparation::Equal, TaskStatus::Done)),
                priority: Some(TaskComparison::new(SqlComparation::Equal, TaskPriority::High)),
                ..Default::default()
            },
        )
        .expect("query should succeed");

        assert_eq!(queried_tasks.len(), 1);
        assert_eq!(queried_tasks[0].id, task_id);

        TaskRepository::remove(&database, task_id).expect("should remove task");

        let removed_task = TaskRepository::find(&database, task_id).expect("search after remove should succeed");
        assert!(removed_task.is_none());
    }
}
