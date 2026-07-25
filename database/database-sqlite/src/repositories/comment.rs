use anyhow::Result;
use ontrack_studio_database::DatabaseAccess;
use ontrack_studio_database::repositories::comment::{CommentData, CommentRepository};
use rusqlite::{Row, params};

use crate::access::DatabaseAccessSqlite;

pub struct CommentRepositorySqlite<A: DatabaseAccess>
{
    _marker: std::marker::PhantomData<A>,
}

impl CommentRepositorySqlite<DatabaseAccessSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<CommentData, rusqlite::Error>
    {
        Ok(CommentData { id: row.get("id")?,
                         entity_type: row.get("entity_type")?,
                         entity_id: row.get("entity_id")?,
                         content: row.get("content")?,
                         author: row.get("author")?,
                         created_at: row.get("created_at")? })
    }
}

impl CommentRepository<DatabaseAccessSqlite> for CommentRepositorySqlite<DatabaseAccessSqlite>
{
    fn insert(&self, database: &DatabaseAccessSqlite, entity_type: i64, entity_id: i64,
              content: &str, author: i64)
              -> Result<()>
    {
        #[rustfmt::skip]
        database.connection().execute(
            "INSERT INTO comment (entity_type, entity_id, content, author, created_at) VALUES (?1, ?2, ?3, ?4, strftime('%s','now'))",
            params![entity_type, entity_id, content, author])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<()>
    {
        database.connection().execute("DELETE FROM comment WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseAccessSqlite, id: i64, data: &CommentData) -> Result<()>
    {
        #[rustfmt::skip]
        database.connection()
                .execute("UPDATE comment SET entity_type = ?1, entity_id = ?2, content = ?3, author = ?4, created_at = ?5 WHERE id = ?6",
                         params![data.entity_type, data.entity_id, data.content, data.author, data.created_at, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseAccessSqlite, id: i64) -> Result<CommentData>
    {
        let comment = database.connection()
                              .prepare("SELECT * FROM comment WHERE id = ?1")?
                              .query_row([id], |row| Self::row_to_data(row))?;
        Ok(comment)
    }

    fn select(&self, database: &DatabaseAccessSqlite) -> Result<Vec<CommentData>>
    {
        let mut comments = Vec::new();
        let mut statement = database.connection().prepare("SELECT * FROM comment")?;

        #[rustfmt::skip]
        statement.query_map([], |row| Self::row_to_data(row))?
                 .for_each(|x| x.map_or((), |comment| comments.push(comment)));

        Ok(comments)
    }
}
