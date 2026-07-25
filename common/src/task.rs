#[derive(serde::Serialize, serde::Deserialize)]
pub struct TaskData
{
    pub id: i64,
    pub summary: String,
    pub description: Option<String>,
    pub assign_member_id: Option<i64>,
    pub priority: i64,
    pub status: i64,
    pub due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum TaskStatus
{
    New,
    NotReady,
    Discussing,
    ToDo,
    InProgress,
    Delayed,
    Blocked,
    Postponed,
    Canceled,
    Done,
}

impl TaskStatus
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::New => 0,
            Self::NotReady => 1,
            Self::Discussing => 2,
            Self::ToDo => 3,
            Self::InProgress => 4,
            Self::Delayed => 5,
            Self::Blocked => 6,
            Self::Postponed => 7,
            Self::Canceled => 8,
            Self::Done => 9,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::New => "New",
            Self::NotReady => "Not Ready",
            Self::Discussing => "Discussing",
            Self::ToDo => "To Do",
            Self::InProgress => "In Progress",
            Self::Delayed => "Delayed",
            Self::Blocked => "Blocked",
            Self::Postponed => "Postponed",
            Self::Canceled => "Canceled",
            Self::Done => "Done",
        }
    }
}

impl Default for TaskStatus
{
    fn default() -> Self
    {
        Self::New
    }
}
impl From<i64> for TaskStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::New,
            1 => Self::NotReady,
            2 => Self::Discussing,
            3 => Self::ToDo,
            4 => Self::InProgress,
            5 => Self::Delayed,
            6 => Self::Blocked,
            7 => Self::Postponed,
            8 => Self::Canceled,
            9 => Self::Done,
            _ => Self::default(),
        }
    }
}

#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum TaskPriority
{
    Backlog,
    Low,
    Medium,
    High,
    Highest,
}

impl TaskPriority
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::Backlog => 0,
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
            Self::Highest => 4,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Backlog => "Backlog",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Highest => "Critical",
        }
    }
}

impl Default for TaskPriority
{
    fn default() -> Self
    {
        Self::Medium
    }
}

impl From<i64> for TaskPriority
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::Backlog,
            1 => Self::Low,
            2 => Self::Medium,
            3 => Self::High,
            4 => Self::Highest,
            _ => Self::default(),
        }
    }
}
