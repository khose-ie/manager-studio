use std::sync::{Arc, Mutex};

use anyhow::{Result, anyhow};
use ontrack_studio_common::data::member::{MemberColumn, MemberColumnName, MemberData, MemberUpdateData};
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
        Ok(MemberData { id: row.get(MemberColumnName::id())?,
                        name: row.get(MemberColumnName::name())?,
                        role: row.get(MemberColumnName::role())?,
                        avatar: row.get(MemberColumnName::avatar())?,
                        active: row.get(MemberColumnName::active())?,
                        active_due_date: row.get(MemberColumnName::active_due_date())?,
                        created_at: row.get(MemberColumnName::created_at())?,
                        updated_at: row.get(MemberColumnName::updated_at())? })
    }
}

impl MemberRepo for MemberRepoSqlite
{
    fn create(&self, name: &str) -> Result<i64>
    {
        let name_name = MemberColumnName::name();
        let active_name = MemberColumnName::active();
        let available_name = MemberColumnName::available();
        let created_at_name = MemberColumnName::created_at();
        let updated_at_name = MemberColumnName::updated_at();

        // #[rustfmt::skip]
        let statements = format!("INSERT INTO members ({name_name}, {active_name}, {available_name}, \
                                  {created_at_name}, {updated_at_name}) VALUES (?1, 1, 1, strftime('%s','now'), \
                                  strftime('%s','now'))");

        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.execute(&statements, &[name])?;
        Ok(connection.last_insert_rowid())
    }

    fn delete(&self, id: i64) -> Result<()>
    {
        let id_name = MemberColumnName::id();
        let available_name = MemberColumnName::available();
        let updated_at_name = MemberColumnName::updated_at();

        // #[rustfmt::skip]
        let statements = format!("UPDATE members SET {available_name} = 0, {updated_at_name} = strftime('%s','now') \
                                  WHERE {id_name} = ?1");

        self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?.execute(&statements, params![id])?;
        Ok(())
    }

    fn update(&self, id: i64, data: &MemberUpdateData) -> Result<()>
    {
        let id_name = MemberColumnName::id();
        let name_name = MemberColumnName::name();
        let role_name = MemberColumnName::role();
        let avatar_name = MemberColumnName::avatar();
        let updated_at_name = MemberColumnName::updated_at();

        // #[rustfmt::skip]
        let statements = format!("UPDATE members SET {name_name} = ?1, {role_name} = ?2, {avatar_name} = ?3, \
                                  {updated_at_name} = strftime('%s','now') WHERE {id_name} = ?4");

        #[rustfmt::skip]
        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![data.name, data.role, data.avatar, id])?;
        Ok(())
    }

    fn update_column(&self, id: i64, column: &MemberColumn) -> Result<()>
    {
        let id_name = MemberColumnName::id();
        let updated_at_name = MemberColumnName::updated_at();

        match column
        {
            MemberColumn::Name(name) =>
            {
                let name_name = MemberColumnName::name();

                let statements = format!("UPDATE members SET {name_name} = ?1, {updated_at_name} = \
                                          strftime('%s','now') WHERE {id_name} = ?2");
                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statements, params![name, id])?;
            },
            MemberColumn::Role(role) =>
            {
                let role_name = MemberColumnName::role();

                let statements = format!("UPDATE members SET {role_name} = ?1, {updated_at_name} = \
                                          strftime('%s','now') WHERE {id_name} = ?2");
                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statements, params![role, id])?;
            },
            MemberColumn::Avatar(avatar) =>
            {
                let avatar_name = MemberColumnName::avatar();

                let statements = format!("UPDATE members SET {avatar_name} = ?1, {updated_at_name} = \
                                          strftime('%s','now') WHERE {id_name} = ?2");
                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statements, params![avatar, id])?;
            },
            MemberColumn::Active(active) =>
            {
                let active_name = MemberColumnName::active();

                let statements = format!("UPDATE members SET {active_name} = ?1, {updated_at_name} = \
                                          strftime('%s','now') WHERE {id_name} = ?2");
                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statements, params![active, id])?;
            },
            MemberColumn::ActiveDueDate(active_due_date) =>
            {
                let active_due_date_name = MemberColumnName::active_due_date();

                let statements = format!("UPDATE members SET {active_due_date_name} = ?1, {updated_at_name} = \
                                          strftime('%s','now') WHERE {id_name} = ?2");
                self.connection
                    .lock()
                    .map_err(|_| anyhow!("Database can't be locked."))?
                    .execute(&statements, params![active_due_date, id])?;
            },
            _ => (),
        }

        Ok(())
    }

    fn update_active_state(&self, id: i64, active: bool, active_due_date: Option<i64>) -> Result<()>
    {
        let id_name = MemberColumnName::id();
        let active_name = MemberColumnName::active();
        let active_due_date_name = MemberColumnName::active_due_date();
        let updated_at_name = MemberColumnName::updated_at();

        // #[rustfmt::skip]
        let statements = format!("UPDATE members SET {active_name} = ?1, {active_due_date_name} = ?2, \
                                  {updated_at_name} = strftime('%s','now') WHERE {id_name} = ?3");

        self.connection
            .lock()
            .map_err(|_| anyhow!("Database can't be locked."))?
            .execute(&statements, params![active, active_due_date, id])?;
        Ok(())
    }

    fn itemize(&self) -> Result<Vec<MemberData>>
    {
        let available_name = MemberColumnName::available();
        let statements = format!("SELECT * FROM members WHERE {available_name} = 1");

        let mut members = Vec::new();
        let connection = self.connection.lock().map_err(|_| anyhow!("Database can't be locked."))?;

        connection.prepare(&statements)?.query_map([], |row| Self::row_to_data(row))?.for_each(|x| {
                                                                                         x.map_or((), |member| {
                                                                                              members.push(member)
                                                                                          })
                                                                                     });

        Ok(members)
    }

    fn retrieve(&self, id: i64) -> Result<MemberData>
    {
        let id_name = MemberColumnName::id();
        let statements = format!("SELECT * FROM members WHERE {id_name} = ?1");

        let member = self.connection
                         .lock()
                         .map_err(|_| anyhow!("Database can't be locked."))?
                         .prepare(&statements)?
                         .query_row([id], |row| Self::row_to_data(row))?;
        Ok(member)
    }
}
