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
            TaskStatus::New => 0,
            TaskStatus::InProgress => 1,
            TaskStatus::Delay => 2,
            TaskStatus::Postponed => 3,
            TaskStatus::Blocked => 4,
            TaskStatus::Canceled => 5,
            TaskStatus::Done => 6,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            TaskStatus::New => "New",
            TaskStatus::InProgress => "In Progress",
            TaskStatus::Delay => "Delay",
            TaskStatus::Postponed => "Postponed",
            TaskStatus::Blocked => "Blocked",
            TaskStatus::Canceled => "Canceled",
            TaskStatus::Done => "Done",
        }
    }
}

impl Default for TaskStatus
{
    fn default() -> Self
    {
        TaskStatus::New
    }
}
impl From<i64> for TaskStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => TaskStatus::New,
            1 => TaskStatus::InProgress,
            2 => TaskStatus::Delay,
            3 => TaskStatus::Postponed,
            4 => TaskStatus::Blocked,
            5 => TaskStatus::Canceled,
            6 => TaskStatus::Done,
            _ => TaskStatus::default(),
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
            TaskPriority::Backlog => 0,
            TaskPriority::Low => 1,
            TaskPriority::Medium => 2,
            TaskPriority::High => 3,
            TaskPriority::Critical => 4,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            TaskPriority::Backlog => "Backlog",
            TaskPriority::Low => "Low",
            TaskPriority::Medium => "Medium",
            TaskPriority::High => "High",
            TaskPriority::Critical => "Critical",
        }
    }
}

impl Default for TaskPriority
{
    fn default() -> Self
    {
        TaskPriority::Medium
    }
}

impl From<i64> for TaskPriority
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => TaskPriority::Backlog,
            1 => TaskPriority::Low,
            2 => TaskPriority::Medium,
            3 => TaskPriority::High,
            4 => TaskPriority::Critical,
            _ => TaskPriority::default(),
        }
    }
}
