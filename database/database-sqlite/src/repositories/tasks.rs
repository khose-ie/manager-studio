use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::task::{TaskColumn, TaskColumnName, TaskData, TaskUpdateData};
use ontrack_studio_common::definitions::{TaskPriority, TaskStatus};
use ontrack_studio_database::repositories::TaskRepo;
use rusqlite::{Connection, Row, params};

pub struct TaskRepoSqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl TaskRepoSqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<TaskData, rusqlite::Error>
    {
        Ok(TaskData { id: row.get(TaskColumnName::id())?,
                      summary: row.get(TaskColumnName::summary())?,
                      description: row.get(TaskColumnName::description())?,
                      assignee: row.get(TaskColumnName::assignee())?,
                      priority: row.get(TaskColumnName::priority())?,
                      status: row.get(TaskColumnName::status())?,
                      due_date: row.get(TaskColumnName::due_date())?,
                      created_at: row.get(TaskColumnName::created_at())?,
                      updated_at: row.get(TaskColumnName::updated_at())? })
    }
}

impl TaskRepo for TaskRepoSqlite
{
    fn create(&self, summary: &str) -> Result<i64>
    {
        let summary_name = TaskColumnName::summary();
        let assignee_name = TaskColumnName::assignee();
        let priority_name = TaskColumnName::priority();
        let status_name = TaskColumnName::status();
        let available_name = TaskColumnName::available();
        let created_at_name = TaskColumnName::created_at();
        let updated_at_name = TaskColumnName::updated_at();

        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        #[rustfmt::skip]
        let statements = format!(
            "INSERT INTO tasks ({summary_name}, {assignee_name}, {priority_name}, {status_name}, {available_name}, {created_at_name}, {updated_at_name}) \
             VALUES (?1, NULL, ?2, ?3, 1, strftime('%s','now'), strftime('%s','now'))"
        );

        #[rustfmt::skip]
        connection.execute(&statements,
                           params![summary, TaskPriority::default().as_int(), TaskStatus::default().as_int()])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = TaskColumnName::id();
        let available_name = TaskColumnName::available();

        let statements = format!("UPDATE tasks SET {available_name} = 0 WHERE {id_name} = ?1");

        self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?.execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, data: &TaskUpdateData) -> Result<()>
    {
        let id_name = TaskColumnName::id();
        let summary_name = TaskColumnName::summary();
        let description_name = TaskColumnName::description();
        let assignee_name = TaskColumnName::assignee();
        let priority_name = TaskColumnName::priority();
        let status_name = TaskColumnName::status();
        let due_date_name = TaskColumnName::due_date();
        let updated_at_name = TaskColumnName::updated_at();

        #[rustfmt::skip]
        let statements = format!(
            "UPDATE tasks SET {summary_name} = ?1, {description_name} = ?2, {assignee_name} = ?3, \
             {priority_name} = ?4, {status_name} = ?5, {due_date_name} = ?6, \
             {updated_at_name} = strftime('%s','now') WHERE {id_name} = ?7",
        );

        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements,
                     params![data.summary, data.description, data.assignee, data.priority, data.status, data.due_date, id])?;
        Ok(())
    }

    fn update_column(&self, id: i64, column: &TaskColumn) -> Result<()>
    {
        let id_name = TaskColumnName::id();
        let updated_at_name = TaskColumnName::updated_at();

        match column
        {
            TaskColumn::Id(_) => (),

            TaskColumn::Summary(summary) =>
            {
                let summary_name = TaskColumnName::summary();

                let statement = format!("UPDATE tasks SET {summary_name} = ?1, {updated_at_name} = \
                                         strftime('%s','now') WHERE {id_name} = ?2");

                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statement, params![summary, id])?;
            },

            TaskColumn::Description(description) =>
            {
                let description_name = TaskColumnName::description();

                let statement = format!("UPDATE tasks SET {description_name} = ?1, {updated_at_name} = \
                                         strftime('%s','now') WHERE {id_name} = ?2");

                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statement, params![description, id])?;
            },

            TaskColumn::Assignee(assignee) =>
            {
                let assignee_name = TaskColumnName::assignee();

                let statement = format!("UPDATE tasks SET {assignee_name} = ?1, {updated_at_name} = \
                                         strftime('%s','now') WHERE {id_name} = ?2");

                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statement, params![assignee, id])?;
            },

            TaskColumn::Priority(priority) =>
            {
                let priority_name = TaskColumnName::priority();

                let statement = format!("UPDATE tasks SET {priority_name} = ?1, {updated_at_name} = \
                                         strftime('%s','now') WHERE {id_name} = ?2");

                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statement, params![priority, id])?;
            },

            TaskColumn::Status(status) =>
            {
                let status_name = TaskColumnName::status();

                let statement = format!("UPDATE tasks SET {status_name} = ?1, {updated_at_name} = \
                                         strftime('%s','now') WHERE {id_name} = ?2");

                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statement, params![status, id])?;
            },

            TaskColumn::DueDate(due_date) =>
            {
                let due_date_name = TaskColumnName::due_date();

                let statement = format!("UPDATE tasks SET {due_date_name} = ?1, {updated_at_name} = \
                                         strftime('%s','now') WHERE {id_name} = ?2");

                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statement, params![due_date, id])?;
            },

            TaskColumn::CreatedAt(_) => (),

            TaskColumn::UpdatedAt(_) => (),
        }

        Ok(())
    }

    fn itemize(&self) -> Result<Vec<TaskData>>
    {
        let available_name = TaskColumnName::available();
        let statements = format!("SELECT * FROM tasks WHERE {available_name} = 1");

        let mut tasks = Vec::new();
        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?.query_map([], |row| Self::row_to_data(row))?.for_each(|x| {
                                                                                         x.map_or((), |task| {
                                                                                              tasks.push(task)
                                                                                          })
                                                                                     });

        Ok(tasks)
    }

    fn retrieve(&self, id: i64) -> Result<TaskData>
    {
        let id_name = TaskColumnName::id();
        let available_name = TaskColumnName::available();
        let statements = format!("SELECT * FROM tasks WHERE {id_name} = ?1 AND {available_name} = 1");

        let task = self.connection
                       .lock()
                       .map_err(|_| anyhow!("Database can't be locked."))?
                       .prepare(&statements)?
                       .query_row([id], |row| Self::row_to_data(row))?;
        Ok(task)
    }

    fn retrieve_less_status(&self, status: i64) -> Result<Vec<TaskData>>
    {
        let status_name = TaskColumnName::status();
        let available_name = TaskColumnName::available();
        let statements = format!("SELECT * FROM tasks WHERE {available_name} = 1 AND {status_name} < ?1");

        let mut tasks = Vec::new();

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .prepare(&statements)?
            .query_map([status], |row| Self::row_to_data(row))?
            .for_each(|x| x.map_or((), |task| tasks.push(task)));
        Ok(tasks)
    }
}
