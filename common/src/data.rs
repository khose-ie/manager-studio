#[derive(serde::Serialize, serde::Deserialize)]
pub struct MemberData
{
    pub id: i64,
    pub name: String,
    pub role: Option<String>,
    pub avatar: Option<String>,
    pub active: bool,
    pub active_due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl MemberData
{
    pub const fn id_name() -> &'static str { "id" }

    pub const fn name_name() -> &'static str { "name" }

    pub const fn role_name() -> &'static str { "role" }

    pub const fn avatar_name() -> &'static str { "avatar" }

    pub const fn active_name() -> &'static str { "active" }

    pub const fn active_due_date_name() -> &'static str { "active_due_date" }

    pub const fn available_name() -> &'static str { "available" }

    pub const fn created_at_name() -> &'static str { "created_at" }

    pub const fn updated_at_name() -> &'static str { "updated_at" }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct TaskData
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub assign_member_id: Option<i64>,
    pub priority: i64,
    pub status: i64,
    pub due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TaskData
{
    pub const fn id_name() -> &'static str { "id" }

    pub const fn summary_name() -> &'static str { "summary" }

    pub const fn description_name() -> &'static str { "description" }

    pub const fn assign_member_id_name() -> &'static str { "assign_member_id" }

    pub const fn priority_name() -> &'static str { "priority" }

    pub const fn status_name() -> &'static str { "status" }

    pub const fn due_date_name() -> &'static str { "due_date" }

    pub const fn available_name() -> &'static str { "available" }

    pub const fn created_at_name() -> &'static str { "created_at" }

    pub const fn updated_at_name() -> &'static str { "updated_at" }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct TaskCommentData
{
    pub id: i64,
    pub task_id: i64,
    pub content: String,
    pub author: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TaskCommentData
{
    pub const fn id_name() -> &'static str { "id" }

    pub const fn task_id_name() -> &'static str { "task_id" }

    pub const fn content_name() -> &'static str { "content" }

    pub const fn author_name() -> &'static str { "author" }

    pub const fn created_at_name() -> &'static str { "created_at" }

    pub const fn updated_at_name() -> &'static str { "updated_at" }
}

pub struct TaskActionData
{
    pub id: i64,
    pub task_id: i64,
    pub comment_id: i64,
    pub summary: String,
    pub assign_member_id: i64,
    pub closed: i32,
    pub due_date: i64,
    pub remark: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TaskActionData
{
    pub const fn id_name() -> &'static str { "id" }

    pub const fn task_id_name() -> &'static str { "task_id" }

    pub const fn comment_id_name() -> &'static str { "comment_id" }

    pub const fn summary_name() -> &'static str { "summary" }

    pub const fn assign_member_id_name() -> &'static str { "assign_member_id" }

    pub const fn closed_name() -> &'static str { "closed" }

    pub const fn due_date_name() -> &'static str { "due_date" }

    pub const fn remark_name() -> &'static str { "remark" }

    pub const fn created_at_name() -> &'static str { "created_at" }

    pub const fn updated_at_name() -> &'static str { "updated_at" }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct TaskActivityData
{
    pub id: i64,
    pub task_id: i64,
    pub member_id: i64,
    pub field: String,
    pub old_value: i64,
    pub new_value: i64,
    pub created_at: i64,
}

impl TaskActivityData
{
    pub const fn id_name() -> &'static str { "id" }

    pub const fn task_id_name() -> &'static str { "task_id" }

    pub const fn member_id_name() -> &'static str { "member_id" }

    pub const fn field_name() -> &'static str { "field" }

    pub const fn old_value_name() -> &'static str { "old_value" }

    pub const fn new_value_name() -> &'static str { "new_value" }

    pub const fn created_at_name() -> &'static str { "created_at" }
}
