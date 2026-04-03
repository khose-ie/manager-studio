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
