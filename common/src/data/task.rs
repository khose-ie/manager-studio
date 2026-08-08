use serde_with::{DisplayFromStr, serde_as};

#[serde_as]
#[derive(Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskData
{
    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub id: i64,

    pub summary: String,

    pub description: Option<String>,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub assignee: Option<i64>,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub priority: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub status: i64,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub due_date: Option<i64>,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub created_at: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub updated_at: i64,
}

#[serde_as]
#[derive(Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskUpdateData
{
    pub summary: String,

    pub description: Option<String>,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub assignee: Option<i64>,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub priority: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub status: i64,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub due_date: Option<i64>,
}

#[serde_as]
#[derive(Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum TaskColumn
{
    #[specta(type = String)]
    Id(#[serde_as(as = "DisplayFromStr")] i64),

    Summary(String),

    Description(Option<String>),

    #[specta(type = Option<String>)]
    Assignee(#[serde_as(as = "Option<DisplayFromStr>")] Option<i64>),

    #[specta(type = String)]
    Priority(#[serde_as(as = "DisplayFromStr")] i64),

    #[specta(type = String)]
    Status(#[serde_as(as = "DisplayFromStr")] i64),

    #[specta(type = Option<String>)]
    DueDate(#[serde_as(as = "Option<DisplayFromStr>")] Option<i64>),

    #[specta(type = String)]
    CreatedAt(#[serde_as(as = "DisplayFromStr")] i64),

    #[specta(type = String)]
    UpdatedAt(#[serde_as(as = "DisplayFromStr")] i64),
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskColumnName
{
    pub id: String,
    pub summary: String,
    pub description: String,
    pub assignee: String,
    pub priority: String,
    pub status: String,
    pub due_date: String,
    pub created_at: String,
    pub updated_at: String,
}

impl TaskColumnName
{
    pub const fn id() -> &'static str { "id" }

    pub const fn summary() -> &'static str { "summary" }

    pub const fn description() -> &'static str { "description" }

    pub const fn assignee() -> &'static str { "assignee" }

    pub const fn priority() -> &'static str { "priority" }

    pub const fn status() -> &'static str { "status" }

    pub const fn due_date() -> &'static str { "due_date" }

    pub const fn available() -> &'static str { "available" }

    pub const fn created_at() -> &'static str { "created_at" }

    pub const fn updated_at() -> &'static str { "updated_at" }
}

impl Default for TaskColumnName
{
    fn default() -> Self
    {
        Self { id: TaskColumnName::id().to_string(),
               summary: TaskColumnName::summary().to_string(),
               description: TaskColumnName::description().to_string(),
               assignee: TaskColumnName::assignee().to_string(),
               priority: TaskColumnName::priority().to_string(),
               status: TaskColumnName::status().to_string(),
               due_date: TaskColumnName::due_date().to_string(),
               created_at: TaskColumnName::created_at().to_string(),
               updated_at: TaskColumnName::updated_at().to_string() }
    }
}
