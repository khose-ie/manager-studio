use ontrack_studio_common::data::task::{TaskColumn, TaskColumnName, TaskData, TaskUpdateData};
use ontrack_studio_common::data::task_activity::TaskActivityData;
use ontrack_studio_common::definitions::{TaskPriority, TaskStatus};
use ontrack_studio_database::database;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};
use specta::Type;

use crate::commands::ViewError;

#[serde_as]
#[derive(Debug)]
#[derive(Deserialize, Serialize, Type)]
pub enum TaskRequest
{
    LoadColumnName,

    LoadPrioritiesText,

    LoadStatusText,

    CreateTask(String),

    DeleteTask(#[specta(type = String)]
               #[serde_as(as = "DisplayFromStr")]
               i64),

    UpdateTask(#[specta(type = String)]
               #[serde_as(as = "DisplayFromStr")]
               i64,
               TaskUpdateData),

    UpdateTaskColumn(#[specta(type = String)]
                     #[serde_as(as = "DisplayFromStr")]
                     i64,
                     TaskColumn),

    ItemizeTasks,

    RetrieveTask(#[specta(type = String)]
                 #[serde_as(as = "DisplayFromStr")]
                 i64),

    ItemizeTaskActivities(#[specta(type = String)]
                          #[serde_as(as = "DisplayFromStr")]
                          i64),
}

#[derive(Deserialize, Serialize, Type)]
pub enum TaskResponse
{
    None,
    TaskColumnName(TaskColumnName),
    TaskPriorities([String; TaskPriority::num()]),
    TaskStatus([String; TaskStatus::num()]),
    TaskData(TaskData),
    TaskList(Vec<TaskData>),
    TaskActivityList(Vec<TaskActivityData>),
}

#[tauri::command]
#[specta::specta]
pub async fn task_execute(command: TaskRequest) -> Result<TaskResponse, ViewError>
{
    match command
    {
        TaskRequest::LoadColumnName => load_column_name().await,
        TaskRequest::LoadPrioritiesText => load_priorities_text().await,
        TaskRequest::LoadStatusText => load_status_text().await,
        TaskRequest::CreateTask(summary) => create_task(&summary).await,
        TaskRequest::DeleteTask(id) => delete_task(id).await,
        TaskRequest::UpdateTask(id, data) => update_task(id, &data).await,
        TaskRequest::UpdateTaskColumn(id, column) => update_task_column(id, &column).await,
        TaskRequest::ItemizeTasks => itemize_tasks().await,
        TaskRequest::RetrieveTask(id) => retrieve_task(id).await,
        TaskRequest::ItemizeTaskActivities(id) => itemize_task_activities(id).await,
    }
}

async fn load_column_name() -> Result<TaskResponse, ViewError>
{
    Ok(TaskResponse::TaskColumnName(TaskColumnName::default()))
}

async fn load_priorities_text() -> Result<TaskResponse, ViewError>
{
    Ok(TaskResponse::TaskPriorities(TaskPriority::itemize_text()))
}

async fn load_status_text() -> Result<TaskResponse, ViewError>
{
    Ok(TaskResponse::TaskStatus(TaskStatus::itemize_text()))
}

async fn create_task(summary: &str) -> Result<TaskResponse, ViewError>
{
    database()?.tasks().create(summary)?;
    Ok(TaskResponse::None)
}

async fn delete_task(id: i64) -> Result<TaskResponse, ViewError>
{
    database()?.tasks().delete(id)?;
    Ok(TaskResponse::None)
}

async fn update_task(id: i64, data: &TaskUpdateData) -> Result<TaskResponse, ViewError>
{
    let task_repo = database()?.tasks();
    let task_activity_repo = database()?.task_activities();

    let old_data = task_repo.retrieve(id)?;

    task_repo.update(id, &data)?;

    if old_data.priority != data.priority
    {
        task_activity_repo.create(id, TaskColumnName::priority(), Some(old_data.priority), Some(data.priority))?;
    }

    if old_data.status != data.status
    {
        task_activity_repo.create(id, TaskColumnName::status(), Some(old_data.status), Some(data.status))?;
    }

    if old_data.assignee != data.assignee
    {
        task_activity_repo.create(id, TaskColumnName::assignee(), old_data.assignee, data.assignee)?;
    }

    Ok(TaskResponse::None)
}

async fn update_task_column(id: i64, column: &TaskColumn) -> Result<TaskResponse, ViewError>
{
    let task_repo = database()?.tasks();
    let task_activity_repo = database()?.task_activities();

    let old_data = task_repo.retrieve(id)?;

    task_repo.update_column(id, &column)?;

    if let TaskColumn::Priority(new_priority) = column
    {
        if old_data.priority != *new_priority
        {
            task_activity_repo.create(id, TaskColumnName::priority(), Some(old_data.priority), Some(*new_priority))?;
        }
    }
    else if let TaskColumn::Status(new_status) = column
    {
        if old_data.status != *new_status
        {
            task_activity_repo.create(id, TaskColumnName::status(), Some(old_data.status), Some(*new_status))?;
        }
    }
    else if let TaskColumn::Assignee(new_assignee) = column
    {
        if old_data.assignee != *new_assignee
        {
            task_activity_repo.create(id, TaskColumnName::assignee(), old_data.assignee, *new_assignee)?;
        }
    }

    Ok(TaskResponse::None)
}

async fn itemize_tasks() -> Result<TaskResponse, ViewError>
{
    Ok(TaskResponse::TaskList(database()?.tasks().itemize()?))
}

async fn retrieve_task(id: i64) -> Result<TaskResponse, ViewError>
{
    Ok(TaskResponse::TaskData(database()?.tasks().retrieve(id)?))
}

async fn itemize_task_activities(task_id: i64) -> Result<TaskResponse, ViewError>
{
    Ok(TaskResponse::TaskActivityList(database()?.task_activities().retrieve_by_task(task_id)?))
}
