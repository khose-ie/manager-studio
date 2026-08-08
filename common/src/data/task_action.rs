use serde_with::{DisplayFromStr, serde_as};

#[serde_as]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskActionData
{
    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub id: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub task_id: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub comment_id: i64,

    pub summary: String,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub assignee: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub closed: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub due_date: i64,

    pub remark: Option<String>,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub created_at: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub updated_at: i64,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskActionColumnName
{
    pub id: String,
    pub task_id: String,
    pub comment_id: String,
    pub summary: String,
    pub assignee: String,
    pub closed: String,
    pub due_date: String,
    pub remark: String,
    pub created_at: String,
    pub updated_at: String,
}

impl TaskActionColumnName
{
    pub const fn id() -> &'static str { "id" }

    pub const fn task_id() -> &'static str { "task_id" }

    pub const fn comment_id() -> &'static str { "comment_id" }

    pub const fn summary() -> &'static str { "summary" }

    pub const fn assignee() -> &'static str { "assignee" }

    pub const fn closed() -> &'static str { "closed" }

    pub const fn due_date() -> &'static str { "due_date" }

    pub const fn remark() -> &'static str { "remark" }

    pub const fn created_at() -> &'static str { "created_at" }

    pub const fn updated_at() -> &'static str { "updated_at" }
}
