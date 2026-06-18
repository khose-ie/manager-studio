use anyhow::Result;
use manager_studio_common::data::{TaskPriority, TaskStatus};
use rusqlite::Row;
use rusqlite::types::Value;

use crate::common::{SqlComparation, SqlRelation};
use crate::samples::{
    SampleCreateBuilder, SampleData, SamplePatch, SampleQueryBuilder, SampleTable, SampleTemplate,
    SampleUpdateBuilder,
};

pub type TaskSample<'a> = SampleTemplate<TaskTable<'a>>;

pub struct TaskData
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

impl SampleData for TaskData
{
    fn from_row(row: &Row) -> Result<Self>
    where
        Self: Sized,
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

pub struct TaskCreateBuilder
{
    pub summary: String,
}

impl TaskCreateBuilder
{
    pub fn new(summary: &str) -> Self
    {
        Self { summary: summary.to_string() }
    }
}

impl SampleCreateBuilder for TaskCreateBuilder
{
    fn crate_sql(&self) -> (&'static str, &'static str, Vec<Value>)
    {
        (
            "summary, status, created_at, updated_at",
            "?1, ?2, strftime('%s','now'), strftime('%s','now')",
            vec![Value::Text(self.summary.clone()), Value::Integer(TaskStatus::default().as_int())],
        )
    }
}

#[derive(Default)]
pub struct TaskUpdateBuilder<'a>
{
    pub summary: Option<&'a str>,
    pub description: SamplePatch<&'a str>,
    pub status: Option<TaskStatus>,
    pub priority: SamplePatch<TaskPriority>,
    pub assign_member_id: SamplePatch<i64>,
}

impl<'a> TaskUpdateBuilder<'a>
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
        self.description = match description
        {
            Some(description) => SamplePatch::set(description),
            None => SamplePatch::clear(),
        };
        self
    }

    pub fn set_status(mut self, status: TaskStatus) -> Self
    {
        self.status = Some(status);
        self
    }

    pub fn set_priority(mut self, priority: Option<TaskPriority>) -> Self
    {
        self.priority = match priority
        {
            Some(priority) => SamplePatch::set(priority),
            None => SamplePatch::clear(),
        };
        self
    }

    pub fn set_assign_member_id(mut self, member_id: Option<i64>) -> Self
    {
        self.assign_member_id = match member_id
        {
            Some(member_id) => SamplePatch::set(member_id),
            None => SamplePatch::clear(),
        };
        self
    }
}

impl SampleUpdateBuilder for TaskUpdateBuilder<'_>
{
    fn update_sql(&self) -> Option<(String, Vec<Value>)>
    {
        let mut sql = String::new();
        let mut params = Vec::new();

        let mut updated = false;

        if let Some(summary) = self.summary
        {
            sql.push_str(&format!("summary = ?{}, ", params.len() + 1));
            params.push(Value::Text(summary.to_string()));
            updated = true;
        }

        match self.description
        {
            SamplePatch::Set(description) =>
            {
                sql.push_str(&format!("description = ?{}, ", params.len() + 1));
                params.push(Value::Text(description.to_string()));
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

pub enum TaskCondition
{
    Status(TaskStatus),
    Priority(TaskPriority),
    AssignMember(i64),
    CreatedAt(i64),
    UpdatedAt(i64),
}

pub struct TaskQueryBuilder
{
    conditions: Vec<(SqlRelation, SqlComparation, TaskCondition)>,
}

impl TaskQueryBuilder
{
    pub fn new() -> Self
    {
        Self { conditions: Vec::new() }
    }

    pub fn push_condition(
        mut self, relation: SqlRelation, comparation: SqlComparation, condition: TaskCondition,
    ) -> Self
    {
        let mut relation = relation;

        self.conditions.is_empty().then(|| relation = SqlRelation::First);
        self.conditions.push((relation, comparation, condition));
        self
    }
}

impl SampleQueryBuilder for TaskQueryBuilder
{
    fn query_sql(&self) -> (String, Vec<Value>)
    {
        let mut sql = String::new();
        let mut params = Vec::new();

        for (relationship, comparation, condition) in &self.conditions
        {
            sql.push_str(relationship.as_str());

            match condition
            {
                TaskCondition::Status(s) =>
                {
                    sql.push_str(&format!("status {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(s.as_int()));
                }
                TaskCondition::Priority(p) =>
                {
                    sql.push_str(&format!("priority {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(p.as_int()));
                }
                TaskCondition::AssignMember(id) =>
                {
                    sql.push_str(&format!("assign_member_id {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*id));
                }
                TaskCondition::CreatedAt(v) =>
                {
                    sql.push_str(&format!("created_at {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*v));
                }
                TaskCondition::UpdatedAt(v) =>
                {
                    sql.push_str(&format!("updated_at {} ?{} ", comparation.as_str(), params.len() + 1));
                    params.push(Value::Integer(*v));
                }
            }
        }

        (sql, params)
    }
}

pub struct TaskTable<'a>
{
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> SampleTable for TaskTable<'a>
{
    type Data = TaskData;

    type CreateBuilder = TaskCreateBuilder;

    type UpdateBuilder = TaskUpdateBuilder<'a>;

    type QueryBuilder = TaskQueryBuilder;

    fn name() -> &'static str
    {
        "task"
    }

    fn columns() -> &'static str
    {
        "id, summary, description, status, priority, assign_member_id, created_at, updated_at"
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::utest::{insert_member, setup_database};

    #[test]
    fn task_sample_supports_create_search_update_query_and_remove()
    {
        let database = setup_database("task_sample");
        let member_id = insert_member(&database, "Alice");

        let task_id = TaskSample::create(&database, &TaskCreateBuilder::new("Write unit test"))
            .expect("should create task");

        let created_task = TaskSample::search(&database, task_id)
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

        TaskSample::update(
            &database,
            task_id,
            TaskUpdateBuilder::new()
                .set_summary("Ship task sample tests")
                .set_description(Some("Cover CRUD operations"))
                .set_status(TaskStatus::Done)
                .set_priority(Some(TaskPriority::High))
                .set_assign_member_id(Some(member_id)),
        )
        .expect("should update task");

        let updated_task = TaskSample::search(&database, task_id)
            .expect("search after update should succeed")
            .expect("updated task should exist");

        assert_eq!(updated_task.summary, "Ship task sample tests");
        assert_eq!(updated_task.description.as_deref(), Some("Cover CRUD operations"));
        assert_eq!(updated_task.status.as_int(), TaskStatus::Done.as_int());
        assert_eq!(
            updated_task.priority.map(|priority| priority.as_int()),
            Some(TaskPriority::High.as_int())
        );
        assert_eq!(updated_task.assign_member_id, Some(member_id));
        assert!(updated_task.updated_at >= updated_task.created_at);

        let second_task_id = TaskSample::create(&database, &TaskCreateBuilder::new("Keep backlog item"))
            .expect("should create second task");

        TaskSample::update(
            &database,
            second_task_id,
            TaskUpdateBuilder::new()
                .set_status(TaskStatus::InProgress)
                .set_priority(Some(TaskPriority::Low)),
        )
        .expect("should update second task");

        let queried_tasks = TaskSample::query(
            &database,
            TaskQueryBuilder::new()
                .push_condition(SqlRelation::And, SqlComparation::Equal, TaskCondition::Status(TaskStatus::Done))
                .push_condition(
                    SqlRelation::And,
                    SqlComparation::Equal,
                    TaskCondition::Priority(TaskPriority::High),
                ),
        )
        .expect("query should succeed");

        assert_eq!(queried_tasks.len(), 1);
        assert_eq!(queried_tasks[0].id, task_id);

        TaskSample::remove(&database, task_id).expect("should remove task");

        let removed_task = TaskSample::search(&database, task_id).expect("search after remove should succeed");
        assert!(removed_task.is_none());
    }
}
