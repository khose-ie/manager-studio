use ontrack_studio_common::data::task_comment::TaskCommentData;
use ontrack_studio_database::database;
use serde_with::{DisplayFromStr, serde_as};

use crate::commands::ViewError;

#[serde_as]
#[derive(serde::Deserialize, serde::Serialize)]
#[derive(specta::Type)]
pub enum TaskCommentRequest
{
    Create(#[specta(type = String)]
           #[serde_as(as = "DisplayFromStr")]
           i64,
           String),

    Delete(#[specta(type = String)]
           #[serde_as(as = "DisplayFromStr")]
           i64),

    Update(#[specta(type = String)]
           #[serde_as(as = "DisplayFromStr")]
           i64,
           String),

    RetrieveByTask(#[specta(type = String)]
                   #[serde_as(as = "DisplayFromStr")]
                   i64),
}

#[derive(serde::Deserialize, serde::Serialize, specta::Type)]
pub enum TaskCommentResponse
{
    None,
    TaskCommentList(Vec<TaskCommentData>),
}

#[tauri::command]
#[specta::specta]
pub async fn task_comment_execute(command: TaskCommentRequest) -> Result<TaskCommentResponse, ViewError>
{
    match command
    {
        TaskCommentRequest::Create(task_id, content) => create_task_comment(task_id, &content, 0).await,
        TaskCommentRequest::Delete(id) => delete_task_comment(id).await,
        TaskCommentRequest::Update(id, content) => update_task_comment(id, &content).await,
        TaskCommentRequest::RetrieveByTask(task_id) => retrieve_task_comments_by_task(task_id).await,
    }
}

async fn create_task_comment(task_id: i64, content: &str, author: i64) -> Result<TaskCommentResponse, ViewError>
{
    database()?.task_comments().create(task_id, content, author)?;
    Ok(TaskCommentResponse::None)
}

async fn delete_task_comment(id: i64) -> Result<TaskCommentResponse, ViewError>
{
    database()?.task_comments().delete(id)?;
    Ok(TaskCommentResponse::None)
}

async fn update_task_comment(id: i64, content: &str) -> Result<TaskCommentResponse, ViewError>
{
    database()?.task_comments().update(id, content)?;
    Ok(TaskCommentResponse::None)
}

async fn retrieve_task_comments_by_task(task_id: i64) -> Result<TaskCommentResponse, ViewError>
{
    let comments = database()?.task_comments().retrieve_by_task(task_id)?;
    Ok(TaskCommentResponse::TaskCommentList(comments))
}
