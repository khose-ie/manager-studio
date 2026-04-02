use std::str::FromStr;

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
    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            TaskPriority::Backlog => "backlog",
            TaskPriority::Low => "low",
            TaskPriority::Medium => "medium",
            TaskPriority::High => "high",
            TaskPriority::Critical => "critical",
        }
    }

    pub fn initial_value() -> String
    {
        TaskPriority::default().to_string()
    }
}

impl Default for TaskPriority
{
    fn default() -> Self
    {
        TaskPriority::Medium
    }
}

impl FromStr for TaskPriority
{
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err>
    {
        match s
        {
            "backlog" => Ok(TaskPriority::Backlog),
            "low" => Ok(TaskPriority::Low),
            "medium" => Ok(TaskPriority::Medium),
            "high" => Ok(TaskPriority::High),
            "critical" => Ok(TaskPriority::Critical),
            _ => Err(anyhow::anyhow!("Invalid task priority: {}", s)), // Return an error if the string does not match any variant
        }
    }
}

impl ToString for TaskPriority
{
    fn to_string(&self) -> String
    {
        self.as_str().to_string()
    }
}
