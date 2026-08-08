use ontrack_studio_common::data::task::{TaskColumn, TaskColumnName, TaskData, TaskUpdateData};
use ontrack_studio_common::data::task_activity::TaskActivityData;
use ontrack_studio_common::definitions::{TaskPriority, TaskStatus};
use ontrack_studio_database::database;

// use serde::{Deserialize, Serialize};
// use serde_with::{DisplayFromStr, serde_as};
// use specta::Type;
use crate::commands::ViewError;

// #[serde_as]
// #[derive(Debug)]
// #[derive(Deserialize, Serialize, Type)]
// pub enum TaskRequest
// {
//     LoadColumnName,

//     LoadPrioritiesText,

//     LoadStatusText,

//     CreateTask(String),

//     DeleteTask(#[specta(type = String)]
//                #[serde_as(as = "DisplayFromStr")]
//                i64),

//     UpdateTask(#[specta(type = String)]
//                #[serde_as(as = "DisplayFromStr")]
//                i64,
//                TaskUpdateData),

//     UpdateTaskColumn(#[specta(type = String)]
//                      #[serde_as(as = "DisplayFromStr")]
//                      i64,
//                      TaskColumn),

//     ItemizeTasks,

//     RetrieveTask(#[specta(type = String)]
//                  #[serde_as(as = "DisplayFromStr")]
//                  i64),

//     ItemizeTaskActivities(#[specta(type = String)]
//                           #[serde_as(as = "DisplayFromStr")]
//                           i64),
// }

// #[derive(Deserialize, Serialize, Type)]
// pub enum TaskResponse
// {
//     None,
//     TaskColumnName(TaskColumnName),
//     TaskPriorities([String; TaskPriority::num()]),
//     TaskStatus([String; TaskStatus::num()]),
//     TaskData(TaskData),
//     TaskList(Vec<TaskData>),
//     TaskActivityList(Vec<TaskActivityData>),
// }

// #[tauri::command]
// #[specta::specta]
// pub async fn task_execute(command: TaskRequest) -> Result<TaskResponse, ViewError>
// {
//     println!("Execute task command: {:?}", command);

//     match command
//     {
//         TaskRequest::LoadColumnName => load_column_name().await,
//         TaskRequest::LoadPrioritiesText => load_priorities_text().await,
//         TaskRequest::LoadStatusText => load_status_text().await,
//         TaskRequest::CreateTask(summary) => create_task(&summary).await,
//         TaskRequest::DeleteTask(id) => delete_task(id).await,
//         TaskRequest::UpdateTask(id, data) => update_task(id, &data).await,
//         TaskRequest::UpdateTaskColumn(id, column) => update_task_column(id, &column).await,
//         TaskRequest::ItemizeTasks => itemize_tasks().await,
//         TaskRequest::RetrieveTask(id) => retrieve_task(id).await,
//         TaskRequest::ItemizeTaskActivities(id) => itemize_task_activities(id).await,
//     }
// }

#[tauri::command]
#[specta::specta]
pub async fn load_column_name() -> Result<TaskColumnName, ViewError> { Ok(TaskColumnName::default()) }

#[tauri::command]
#[specta::specta]
pub async fn load_priorities_text() -> Result<[String; TaskPriority::num()], ViewError>
{
    Ok(TaskPriority::itemize_text())
}

#[tauri::command]
#[specta::specta]
pub async fn load_status_text() -> Result<[String; TaskStatus::num()], ViewError> { Ok(TaskStatus::itemize_text()) }

#[tauri::command]
#[specta::specta]
pub async fn create_task(summary: &str) -> Result<(), ViewError>
{
    database()?.tasks().create(summary)?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn delete_task(id: String) -> Result<(), ViewError>
{
    database()?.tasks().delete(id.parse()?)?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn update_task(id: String, data: TaskUpdateData) -> Result<(), ViewError>
{
    let task_repo = database()?.tasks();
    let task_activity_repo = database()?.task_activities();

    let old_data = task_repo.retrieve(id.parse()?)?;

    task_repo.update(id.parse()?, &data)?;

    if old_data.priority != data.priority
    {
        task_activity_repo.create(id.parse()?,
                                  TaskColumnName::priority(),
                                  Some(old_data.priority),
                                  Some(data.priority))?;
    }

    if old_data.status != data.status
    {
        task_activity_repo.create(id.parse()?, TaskColumnName::status(), Some(old_data.status), Some(data.status))?;
    }

    if old_data.assignee != data.assignee
    {
        task_activity_repo.create(id.parse()?, TaskColumnName::assignee(), old_data.assignee, data.assignee)?;
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn update_task_column(id: String, column: TaskColumn) -> Result<(), ViewError>
{
    let task_repo = database()?.tasks();
    let task_activity_repo = database()?.task_activities();

    let old_data = task_repo.retrieve(id.parse()?)?;

    task_repo.update_column(id.parse()?, &column)?;

    if let TaskColumn::Priority(new_priority) = column
    {
        if old_data.priority != new_priority
        {
            task_activity_repo.create(id.parse()?,
                                      TaskColumnName::priority(),
                                      Some(old_data.priority),
                                      Some(new_priority))?;
        }
    }
    else if let TaskColumn::Status(new_status) = column
    {
        if old_data.status != new_status
        {
            task_activity_repo.create(id.parse()?, TaskColumnName::status(), Some(old_data.status), Some(new_status))?;
        }
    }
    else if let TaskColumn::Assignee(new_assignee) = column
    {
        if old_data.assignee != new_assignee
        {
            task_activity_repo.create(id.parse()?, TaskColumnName::assignee(), old_data.assignee, new_assignee)?;
        }
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn itemize_tasks() -> Result<Vec<TaskData>, ViewError> { Ok(database()?.tasks().itemize()?) }

#[tauri::command]
#[specta::specta]
pub async fn retrieve_task(id: String) -> Result<TaskData, ViewError> { Ok(database()?.tasks().retrieve(id.parse()?)?) }

#[tauri::command]
#[specta::specta]
pub async fn itemize_task_activities(task_id: String) -> Result<Vec<TaskActivityData>, ViewError>
{
    Ok(database()?.task_activities().retrieve_by_task(task_id.parse()?)?)
}
