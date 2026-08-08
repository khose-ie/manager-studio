use serde_with::{DisplayFromStr, serde_as};

#[serde_as]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskActivityData
{
    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub id: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub task_id: i64,

    pub field: String,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub old_value: Option<i64>,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub new_value: Option<i64>,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub created_at: i64,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskActivityColumnName
{
    pub id: String,
    pub task_id: String,
    pub field: String,
    pub old_value: String,
    pub new_value: String,
    pub created_at: String,
}

impl TaskActivityColumnName
{
    pub const fn id() -> &'static str { "id" }

    pub const fn task_id() -> &'static str { "task_id" }

    pub const fn field() -> &'static str { "field" }

    pub const fn old_value() -> &'static str { "old_value" }

    pub const fn new_value() -> &'static str { "new_value" }

    pub const fn created_at() -> &'static str { "created_at" }
}
