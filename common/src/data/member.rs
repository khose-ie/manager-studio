use serde_with::{DisplayFromStr, serde_as};

#[serde_as]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MemberData
{
    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub id: i64,

    pub name: String,
    pub role: Option<String>,
    pub avatar: Option<String>,
    pub active: bool,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub active_due_date: Option<i64>,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub created_at: i64,

    #[specta(type = String)]
    #[serde_as(as = "DisplayFromStr")]
    pub updated_at: i64,
}

#[serde_as]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MemberUpdateData
{
    pub name: String,
    pub role: Option<String>,
    pub avatar: Option<String>,
    pub active: bool,

    #[specta(type = Option<String>)]
    #[serde_as(as = "Option<DisplayFromStr>")]
    pub active_due_date: Option<i64>,
}

#[serde_as]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum MemberColumn
{
    
    Id(#[serde_as(as = "DisplayFromStr")] i64),
    Name(String),
    Role(Option<String>),
    Avatar(Option<String>),
    Active(bool),
    ActiveDueDate(#[serde_as(as = "Option<DisplayFromStr>")] Option<i64>),
    CreatedAt(#[serde_as(as = "DisplayFromStr")] i64),
    UpdatedAt(#[serde_as(as = "DisplayFromStr")] i64),
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MemberColumnName
{
    pub id: String,
    pub name: String,
    pub role: String,
    pub avatar: String,
    pub active: String,
    pub active_due_date: String,
    pub available: String,
    pub created_at: String,
    pub updated_at: String,
}

impl MemberColumnName
{
    pub const fn id() -> &'static str { "id" }

    pub const fn name() -> &'static str { "name" }

    pub const fn role() -> &'static str { "role" }

    pub const fn avatar() -> &'static str { "avatar" }

    pub const fn active() -> &'static str { "active" }

    pub const fn active_due_date() -> &'static str { "active_due_date" }

    pub const fn available() -> &'static str { "available" }

    pub const fn created_at() -> &'static str { "created_at" }

    pub const fn updated_at() -> &'static str { "updated_at" }
}

impl Default for MemberColumnName
{
    fn default() -> Self
    {
        Self { id: Self::id().to_string(),
               name: Self::name().to_string(),
               role: Self::role().to_string(),
               avatar: Self::avatar().to_string(),
               active: Self::active().to_string(),
               active_due_date: Self::active_due_date().to_string(),
               available: Self::available().to_string(),
               created_at: Self::created_at().to_string(),
               updated_at: Self::updated_at().to_string() }
    }
}
