use std::error::Error;
use std::fmt::Display;

pub mod member;
pub mod task;
pub mod task_comment;

#[derive(Debug)]
#[derive(serde::Deserialize, serde::Serialize, specta::Type)]
pub struct ViewError
{
    description: String,
}

impl Display for ViewError
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.description) }
}

impl Error for ViewError
{
    fn description(&self) -> &str { &self.description }
}

impl From<anyhow::Error> for ViewError
{
    fn from(err: anyhow::Error) -> Self { ViewError { description: err.to_string() } }
}

