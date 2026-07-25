use std::fs::{exists, write};
use std::ops::Not;

use anyhow::{Ok, Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct UserProfile
{
    pub username: String,
    pub email: String,
    pub avatar: Option<String>,
}

impl Default for UserProfile
{
    fn default() -> Self
    {
        Self { username: String::from("Myself"),
               email: String::from("user@email.com"),
               avatar: None }
    }
}

#[derive(Serialize, Deserialize)]
pub struct DatabaseProfile
{
    pub current: String,
    pub recent_databases: Vec<String>,
}

impl Default for DatabaseProfile
{
    fn default() -> Self
    {
        Self { current: "ontrack-studio.database".to_string(), recent_databases: Vec::new() }
    }
}

#[derive(Serialize, Deserialize)]
pub struct ConfigurationData
{
    pub user: UserProfile,
    pub databases: DatabaseProfile,
}

impl ConfigurationData
{
    pub fn check_completeness(&self) -> Result<()> { todo!() }
}

impl Default for ConfigurationData
{
    fn default() -> Self
    {
        Self { user: UserProfile::default(), databases: DatabaseProfile::default() }
    }
}

pub struct Configuration
{
    path: &'static str,
    data: ConfigurationData,
}

impl Configuration
{
    pub fn new(path: &'static str) -> Result<Self>
    {
        if exists(path)?.not()
        {
            write(path, toml::to_string(&ConfigurationData::default())?)?;
        }

        let data: ConfigurationData = toml::from_str(&std::fs::read_to_string(path)?)?;

        // data.check_completeness()?;

        Ok(Self { path, data })
    }

    pub fn data(&mut self) -> &mut ConfigurationData { &mut self.data }

    pub fn save(&self) -> Result<()>
    {
        std::fs::write(&self.path, toml::to_string(&self.data)?)?;
        Ok(())
    }
}

// static OnceLock<Mutex

// pub fn initialize_configuration() -> Result<()>
// {
//     let configuration = Configuration::new("settings.toml")?;

//     Ok(())
// }

// pub fn configuration() ->
