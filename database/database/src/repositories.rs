// mod actions;
// mod comment;
// mod entity;
// mod entity_link;
// mod module;

use anyhow::Result;
use ontrack_studio_common::data::member::{MemberColumn, MemberData, MemberUpdateData};
use ontrack_studio_common::data::task::{TaskColumn, TaskData, TaskUpdateData};
use ontrack_studio_common::data::task_action::TaskActionData;
use ontrack_studio_common::data::task_activity::TaskActivityData;
use ontrack_studio_common::data::task_comment::TaskCommentData;

pub trait MemberRepo
{
    fn create(&self, name: &str) -> Result<i64>;
    fn delete(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, data: &MemberUpdateData) -> Result<()>;
    fn update_column(&self, id: i64, column: &MemberColumn) -> Result<()>;
    fn update_active_state(&self, id: i64, active: bool, active_due_date: Option<i64>) -> Result<()>;
    fn itemize(&self) -> Result<Vec<MemberData>>;
    fn retrieve(&self, id: i64) -> Result<MemberData>;
}

pub trait TaskRepo
{
    fn create(&self, summary: &str) -> Result<i64>;
    fn delete(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, data: &TaskUpdateData) -> Result<()>;
    fn update_column(&self, id: i64, column: &TaskColumn) -> Result<()>;
    fn itemize(&self) -> Result<Vec<TaskData>>;
    fn retrieve(&self, id: i64) -> Result<TaskData>;
    fn retrieve_less_status(&self, statuses: i64) -> Result<Vec<TaskData>>;
}

pub trait TaskCommentRepo
{
    fn create(&self, task_id: i64, content: &str, author: i64) -> Result<i64>;
    fn delete(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, content: &str) -> Result<()>;
    fn retrieve(&self, id: i64) -> Result<TaskCommentData>;
    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskCommentData>>;
}

pub trait TaskActionRepo
{
    fn create(&self, task_id: i64, comment_id: i64, summary: &str, assignee: i64, due_date: i64) -> Result<i64>;
    fn delete(&self, id: i64) -> Result<()>;
    fn update(&self, id: i64, summary: &str, assignee: i64, due_date: i64) -> Result<()>;
    fn update_to_close(&self, id: i64, remark: Option<&str>) -> Result<()>;
    fn update_to_reopen(&self, id: i64, remark: Option<&str>) -> Result<()>;
    fn retrieve(&self, id: i64) -> Result<TaskActionData>;
    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskActionData>>;
    fn retrieve_by_comment(&self, comment_id: i64) -> Result<Vec<TaskActionData>>;
    fn retrieve_by_assignee(&self, member_id: i64) -> Result<Vec<TaskActionData>>;
}

pub trait TaskActivityRepo
{
    fn create(&self, task_id: i64, field: &str, old_value: Option<i64>, new_value: Option<i64>) -> Result<i64>;
    fn retrieve_by_task(&self, task_id: i64) -> Result<Vec<TaskActivityData>>;
}
