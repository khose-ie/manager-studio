use manager_studio_database::task::{TaskData, TaskQueryBuilder, TaskSample};
use serde::Serialize;

#[derive(Serialize)]
pub struct TaskDto
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub status: &'static str,
    pub priority: Option<&'static str>,
    pub assign_member_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<TaskData> for TaskDto
{
    fn from(task: TaskData) -> Self
    {
        Self {
            id: task.id,
            summary: task.summary,
            description: task.description,
            status: task.status.as_str(),
            priority: task.priority.map(|x| x.as_str()),
            assign_member_id: task.assign_member_id,
            created_at: task.created_at,
            updated_at: task.updated_at,
        }
    }
}

use tauri::State;

use crate::database::DatabaseState;

#[tauri::command]
pub fn get_tasks(database: State<DatabaseState>) -> Result<Vec<TaskDto>, String>
{
    // let tasks = TaskSample::all(&database)
    //     .map_err(|e| e.to_string())?;

    let database = database.lock().map_err(|e| e.to_string())?;

    TaskSample::query(&database, TaskQueryBuilder::new())
        .map(|tasks| tasks.into_iter().map(TaskDto::from).collect())
        .map_err(|e| e.to_string())
        .inspect_err(|x| println!("{}", x))

    // Ok(tasks.into_iter().map(TaskDto::from).collect())
}
