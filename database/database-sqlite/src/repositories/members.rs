use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::MemberData;
use ontrack_studio_database::repositories::MemberRepo;
use rusqlite::{Connection, Row, params};

pub struct MemberRepoSqlite
{
    connection: Arc<Mutex<Connection>>,
}

impl MemberRepoSqlite
{
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self { Self { connection } }

    pub fn row_to_data(row: &Row) -> Result<MemberData, rusqlite::Error>
    {
        Ok(MemberData { id: row.get(MemberData::id_name())?,
                        name: row.get(MemberData::name_name())?,
                        role: row.get(MemberData::role_name())?,
                        avatar: row.get(MemberData::avatar_name())?,
                        active: row.get(MemberData::active_name())?,
                        active_due_date: row.get(MemberData::active_due_date_name())?,
                        created_at: row.get(MemberData::created_at_name())?,
                        updated_at: row.get(MemberData::updated_at_name())? })
    }
}

impl MemberRepo for MemberRepoSqlite
{
    fn create(&self, name: &str) -> Result<i64>
    {
        let name_name = MemberData::name_name();
        let active_name = MemberData::active_name();
        let available_name = MemberData::available_name();
        let created_at_name = MemberData::created_at_name();
        let updated_at_name = MemberData::updated_at_name();

        #[rustfmt::skip]
        let statements = format!(
            "INSERT INTO members ({name_name}, {active_name}, {available_name}, {created_at_name}, {updated_at_name}) \
             VALUES (?1, 1, 1, strftime('%s','now'), strftime('%s','now'))"
        );

        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, &[name])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = MemberData::id_name();
        let available_name = MemberData::available_name();
        let updated_at_name = MemberData::updated_at_name();

        #[rustfmt::skip]
        let statements = 
            format!("UPDATE members SET {available_name} = 0, {updated_at_name} = strftime('%s','now') \
                    WHERE {id_name} = ?1");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, name: &str, role: Option<&str>, avatar: Option<&str>) -> Result<()>
    {
        let id_name = MemberData::id_name();
        let name_name = MemberData::name_name();
        let role_name = MemberData::role_name();
        let avatar_name = MemberData::avatar_name();
        let updated_at_name = MemberData::updated_at_name();

        #[rustfmt::skip]
        let statements = 
            format!("UPDATE members SET {name_name} = ?1, {role_name} = ?2, {avatar_name} = ?3, \
                    {updated_at_name} = strftime('%s','now') WHERE {id_name} = ?4");

        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![name, role, avatar, id])?;
        Ok(())
    }

    fn update_active(&self, id: i64, active: bool, active_due_date: Option<i64>) -> Result<()>
    {
        let id_name = MemberData::id_name();
        let active_name = MemberData::active_name();
        let active_due_date_name = MemberData::active_due_date_name();
        let updated_at_name = MemberData::updated_at_name();

        #[rustfmt::skip]
        let statements = 
            format!("UPDATE members SET {active_name} = ?1, {active_due_date_name} = ?2, \
                    {updated_at_name} = strftime('%s','now') WHERE {id_name} = ?3");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![active, active_due_date, id])?;
        Ok(())
    }

    fn itemize(&self) -> Result<Vec<MemberData>>
    {
        let available_name = MemberData::available_name();
        let statements = format!("SELECT * FROM members WHERE {available_name} = 1");

        let mut members = Vec::new();
        let connection =
            self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?
                  .query_map([], |row| Self::row_to_data(row))?
                  .for_each(|x| x.map_or((), |member| members.push(member)));

        Ok(members)
    }

    fn retrieve(&self, id: i64) -> Result<MemberData>
    {
        let id_name = MemberData::id_name();
        let statements = format!("SELECT * FROM members WHERE {id_name} = ?1");

        let member = self.connection
                         .lock()
                         .map_err(|_| anyhow!("Database can't be locked."))?
                         .prepare(&statements)?
                         .query_row([id], |row| Self::row_to_data(row))?;
        Ok(member)
    }
}
