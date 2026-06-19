use anyhow::Result;
use manager_studio_database::Database;
use manager_studio_database::repositories::member::{MemberData, MemberRepository};
use rusqlite::{Row, params};

use crate::DatabaseSqlite;

pub struct MemberSqlite<DB: Database>
{
    _marker: std::marker::PhantomData<DB>,
}

impl MemberSqlite<DatabaseSqlite>
{
    pub fn row_to_data(row: &Row) -> Result<MemberData, rusqlite::Error>
    {
        Ok(MemberData { id: row.get("id")?,
                        name: row.get("name")?,
                        role: row.get("role")?,
                        active: row.get("active")?,
                        active_due_date: row.get("active_due_date")?,
                        created_at: row.get("created_at")?,
                        updated_at: row.get("updated_at")? })
    }
}

impl MemberRepository<DatabaseSqlite> for MemberSqlite<DatabaseSqlite>
{
    fn insert(&self, database: &DatabaseSqlite, name: &str, role: &str) -> Result<()>
    {
        database.connection()
                .execute("INSERT INTO member (name, role, active, created_at, updated_at) \
                          VALUES (?1, ?2, 1, strftime('%s','now'), strftime('%s','now'))",
                         &[name, role])?;
        Ok(())
    }

    fn remove(&self, database: &DatabaseSqlite, id: i64) -> anyhow::Result<()>
    {
        database.connection().execute("DELETE FROM member WHERE id = ?1", [id])?;
        Ok(())
    }

    fn update(&self, database: &DatabaseSqlite, id: i64, data: &MemberData) -> anyhow::Result<()>
    {
        #[rustfmt::skip]
        database.connection()
                .execute("UPDATE member SET name = ?1, role = ?2, active = ?3, active_due_date = ?4, updated_at = strftime('%s','now') WHERE id = ?5",
                         params![&data.name, &data.role, data.active, data.active_due_date, id])?;
        Ok(())
    }

    fn search(&self, database: &DatabaseSqlite, id: i64) -> anyhow::Result<MemberData>
    {
        #[rustfmt::skip]
        let member =
            database.connection()
                    .prepare("SELECT id, name, role, active, active_due_date, created_at, updated_at FROM member WHERE id = ?1")?
                    .query_row([id], |row| Self::row_to_data(row))?;
        Ok(member)
    }

    fn select(&self, database: &DatabaseSqlite) -> Result<Vec<MemberData>>
    {
        let mut statement =
            database.connection().prepare("SELECT id, name, role, active, active_due_date, \
                                            created_at, updated_at FROM member")?;
        let member_iter = statement.query_map([], |row| Self::row_to_data(row))?;
        let mut members = Vec::new();

        member_iter.for_each(|x| x.map_or((), |m| members.push(m)));

        Ok(members)
    }
}
