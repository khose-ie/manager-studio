use std::sync::{Arc, Mutex};

use anyhow::Result;
use ontrack_studio_common::member::MemberData;
use ontrack_studio_database::repositories::MemberRepository;
use rusqlite::{Connection, Row, params};

pub struct MemberRepositorySqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl MemberRepositorySqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<MemberData, rusqlite::Error>
    {
        Ok(MemberData { id: row.get("id")?,
                        name: row.get("name")?,
                        role: row.get("role")?,
                        avatar: row.get("avatar")?,
                        active: row.get("active")?,
                        active_due_date: row.get("active_due_date")?,
                        created_at: row.get("created_at")?,
                        updated_at: row.get("updated_at")? })
    }
}

impl MemberRepository for MemberRepositorySqlite
{
    fn create(&self, name: &str, role: &str) -> Result<()>
    {
        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow::anyhow!("Database can't be locked."))?
            .execute("INSERT INTO members (name, role, active, created_at, updated_at) VALUES (?1, ?2, 1, strftime('%s','now'), strftime('%s','now'))",
                     &[name, role])?;
        Ok(())
    }

    fn remove(&self, id: i64) -> Result<()>
    {
        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow::anyhow!("Database can't be locked."))?
            .execute("UPDATE members SET available = 0, updated_at = strftime('%s','now') WHERE id = ?1",
                     params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, data: &MemberData) -> Result<()>
    {
        #[rustfmt::skip]
        self.connection
            .lock().map_err(|_| anyhow::anyhow!("Database can't be locked."))?
            .execute("UPDATE members SET name = ?1, role = ?2, avatar = ?3, active = ?4, active_due_date = ?5, updated_at = strftime('%s','now') WHERE id = ?6",
                     params![&data.name, &data.role, &data.avatar, data.active, data.active_due_date, id])?;
        Ok(())
    }

    fn search(&self, id: i64) -> Result<MemberData>
    {
        #[rustfmt::skip]
        let member =
            self.connection
                    .lock().map_err(|_| anyhow::anyhow!("Database can't be locked."))?
                    .prepare("SELECT * FROM members WHERE id = ?1")?
                    .query_row([id], |row| Self::row_to_data(row))?;
        Ok(member)
    }

    fn list(&self) -> Result<Vec<MemberData>>
    {
        let mut members = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow::anyhow!("Database can't be locked."))?;

        connection.prepare("SELECT * FROM members WHERE available = 1")?
                  .query_map([], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |member| members.push(member)));

        Ok(members)
    }
}
