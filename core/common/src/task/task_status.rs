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
