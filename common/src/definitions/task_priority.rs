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
