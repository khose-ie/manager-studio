use ontrack_studio_common::data::{MemberData, TaskActionData, TaskActivityData, TaskCommentData, TaskData};
use ontrack_studio_database::database;

#[tauri::command]
pub async fn create_member(name: &str) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .members()
              .create(name)
              .map_err(|e| e.to_string())
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn delete_member(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.members().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_member(id: i64, name: &str, role: Option<&str>, avatar: Option<&str>) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.members().update(id, name, role, avatar).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn retrieve_member(id: i64) -> Result<MemberData, String>
{
    database().map_err(|e| e.to_string())?.members().retrieve(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn itemize_members() -> Result<Vec<MemberData>, String>
{
    database().map_err(|e| e.to_string())?.members().itemize().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_task(summary: &str) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .tasks()
              .create(summary)
              .map_err(|e| e.to_string())
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn delete_task(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.tasks().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_task(id: i64, data: TaskData) -> Result<(), String>
{
    let task_repo = database().map_err(|e| e.to_string())?.tasks();
    let task_acvity_repo = database().map_err(|e| e.to_string())?.task_activities();

    let old_data = task_repo.retrieve(id).map_err(|e| e.to_string())?;

    task_repo.update(id,
                     &data.summary,
                     data.description.as_deref(),
                     data.assignee,
                     data.priority,
                     data.status,
                     data.due_date)
             .map_err(|e| e.to_string())?;

    if old_data.status != data.status
    {
        task_acvity_repo.create(id, TaskData::status_name(), Some(old_data.status), Some(data.status))
                        .map_err(|e| e.to_string())?;
    }

    if old_data.assignee != data.assignee
    {
        task_acvity_repo.create(id, TaskData::assignee_name(), old_data.assignee, data.assignee)
                        .map_err(|e| e.to_string())?;
    }

    if old_data.priority != data.priority
    {
        task_acvity_repo.create(id, TaskData::priority_name(), Some(old_data.priority), Some(data.priority))
                        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn itemize_tasks() -> Result<Vec<TaskData>, String>
{
    database().map_err(|e| e.to_string())?.tasks().itemize().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn retrieve_task(id: i64) -> Result<TaskData, String>
{
    database().map_err(|e| e.to_string())?.tasks().retrieve(id).map_err(|e| e.to_string())
}

// #[tauri::command]
// pub async fn retrieve_tasks_less_status(statuses: i64) -> Result<Vec<TaskData>, String>
// {
//     database().map_err(|e| e.to_string())?.tasks().retrieve_less_status(statuses).map_err(|e| e.to_string())
// }

#[tauri::command]
pub async fn retrieve_task_activities_by_task(task_id: i64) -> Result<Vec<TaskActivityData>, String>
{
    database().map_err(|e| e.to_string())?.task_activities().retrieve_by_task(task_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_task_comment(task_id: i64, content: &str, author: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .task_comments()
              .create(task_id, content, author)
              .map_err(|e| e.to_string())
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn delete_task_comment(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_comments().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_task_comment(id: i64, content: &str) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_comments().update(id, content).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn retrieve_task_comments_by_task(task_id: i64) -> Result<Vec<TaskCommentData>, String>
{
    database().map_err(|e| e.to_string())?.task_comments().retrieve_by_task(task_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_task_action(task_id: i64, comment_id: i64, summary: &str, assignee: i64, due_date: i64)
                                -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .task_actions()
              .create(task_id, comment_id, summary, assignee, due_date)
              .map_err(|e| e.to_string())
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn delete_task_action(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_actions().delete(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_task_action(id: i64, summary: &str, assignee: i64, due_date: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .task_actions()
              .update(id, summary, assignee, due_date)
              .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_task_action_to_close(id: i64, remark: Option<&str>) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_actions().update_to_close(id, remark).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_task_action_to_reopen(id: i64, remark: Option<&str>) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_actions().update_to_reopen(id, remark).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn retrieve_task_action_by_task(task_id: i64) -> Result<Vec<TaskActionData>, String>
{
    database().map_err(|e| e.to_string())?.task_actions().retrieve_by_task(task_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn retrieve_task_action_by_comment(comment_id: i64) -> Result<Vec<TaskActionData>, String>
{
    database().map_err(|e| e.to_string())?.task_actions().retrieve_by_comment(comment_id).map_err(|e| e.to_string())
}
