use std::str::FromStr;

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
    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            TaskStatus::New => "new",
            TaskStatus::InProgress => "in_progress",
            TaskStatus::Delay => "delay",
            TaskStatus::Postponed => "postponed",
            TaskStatus::Blocked => "blocked",
            TaskStatus::Canceled => "canceled",
            TaskStatus::Done => "done",
        }
    }

    pub fn initial_value() -> String
    {
        TaskStatus::default().to_string()
    }
}

impl Default for TaskStatus
{
    fn default() -> Self
    {
        TaskStatus::New
    }
}

impl FromStr for TaskStatus
{
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err>
    {
        match s
        {
            "new" => Ok(TaskStatus::New),
            "in_progress" => Ok(TaskStatus::InProgress),
            "delay" => Ok(TaskStatus::Delay),
            "postponed" => Ok(TaskStatus::Postponed),
            "blocked" => Ok(TaskStatus::Blocked),
            "canceled" => Ok(TaskStatus::Canceled),
            "done" => Ok(TaskStatus::Done),
            _ => Err(anyhow::anyhow!("Invalid task status: {}", s)), // Return an error if the string does not match any variant
        }
    }
}

impl ToString for TaskStatus
{
    fn to_string(&self) -> String
    {
        self.as_str().to_string()
    }
}
