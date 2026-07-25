#[derive(serde::Serialize, serde::Deserialize)]
pub struct MemberData
{
    pub id: i64,
    pub name: String,
    pub role: Option<String>,
    pub avatar: Option<String>,
    pub active: bool,
    pub active_due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}
