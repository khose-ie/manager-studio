async fn create_task_action(task_id: i64, comment_id: i64, summary: &str, assignee: i64, due_date: i64)
                            -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .task_actions()
              .create(task_id, comment_id, summary, assignee, due_date)
              .map_err(|e| e.to_string())
              .inspect_err(|e| println!("{e}"))?;
    Ok(())
}

async fn delete_task_action(id: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_actions().delete(id).map_err(|e| e.to_string())
}

async fn update_task_action(id: i64, summary: &str, assignee: i64, due_date: i64) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?
              .task_actions()
              .update(id, summary, assignee, due_date)
              .map_err(|e| e.to_string())
}

async fn update_task_action_to_close(id: i64, remark: Option<&str>) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_actions().update_to_close(id, remark).map_err(|e| e.to_string())
}

async fn update_task_action_to_reopen(id: i64, remark: Option<&str>) -> Result<(), String>
{
    database().map_err(|e| e.to_string())?.task_actions().update_to_reopen(id, remark).map_err(|e| e.to_string())
}

async fn retrieve_task_action_by_task(task_id: i64) -> Result<Vec<TaskActionData>, String>
{
    database().map_err(|e| e.to_string())?.task_actions().retrieve_by_task(task_id).map_err(|e| e.to_string())
}

async fn retrieve_task_action_by_comment(comment_id: i64) -> Result<Vec<TaskActionData>, String>
{
    database().map_err(|e| e.to_string())?.task_actions().retrieve_by_comment(comment_id).map_err(|e| e.to_string())
}
