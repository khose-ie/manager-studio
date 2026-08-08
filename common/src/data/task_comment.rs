use serde_with::{DisplayFromStr, serde_as};

#[serde_as]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskCommentData
{
    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub id: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub task_id: i64,

    pub content: String,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub author: i64,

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
pub struct TaskCommentColumnName
{
    pub id: String,
    pub task_id: String,
    pub content: String,
    pub author: String,
    pub created_at: String,
    pub updated_at: String,
}

impl TaskCommentColumnName
{
    pub const fn id() -> &'static str { "id" }

    pub const fn task_id() -> &'static str { "task_id" }

    pub const fn content() -> &'static str { "content" }

    pub const fn author() -> &'static str { "author" }

    pub const fn created_at() -> &'static str { "created_at" }

    pub const fn updated_at() -> &'static str { "updated_at" }
}
