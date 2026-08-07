#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskActionData
{
    pub id: i64,
    pub task_id: i64,
    pub comment_id: i64,
    pub summary: String,
    pub assignee: i64,
    pub closed: i32,
    pub due_date: i64,
    pub remark: Option<String>,
    pub created_at: i64,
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
