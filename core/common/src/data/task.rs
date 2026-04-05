#[derive(Clone, Copy)]
pub enum TaskStatus
{
    New,
    InProgress,
    Delay,
    Postponed,
    Blocked,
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
            Self::InProgress => 1,
            Self::Delay => 2,
            Self::Postponed => 3,
            Self::Blocked => 4,
            Self::Canceled => 5,
            Self::Done => 6,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::New => "New",
            Self::InProgress => "In Progress",
            Self::Delay => "Delay",
            Self::Postponed => "Postponed",
            Self::Blocked => "Blocked",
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
            1 => Self::InProgress,
            2 => Self::Delay,
            3 => Self::Postponed,
            4 => Self::Blocked,
            5 => Self::Canceled,
            6 => Self::Done,
            _ => Self::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum TaskPriority
{
    Backlog,
    Low,
    Medium,
    High,
    Critical,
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
            Self::Critical => 4,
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
            Self::Critical => "Critical",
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
            4 => Self::Critical,
            _ => Self::default(),
        }
    }
}
