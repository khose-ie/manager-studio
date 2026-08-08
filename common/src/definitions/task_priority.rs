#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum TaskPriority
{
    Highest,
    High,
    Medium,
    Low,
    Backlog,
}

impl TaskPriority
{
    pub const fn num() -> usize { 5 }

    pub fn itemize_text() -> [String; Self::num()]
    {
        [Self::Highest.as_str().to_string(),
         Self::High.as_str().to_string(),
         Self::Medium.as_str().to_string(),
         Self::Low.as_str().to_string(),
         Self::Backlog.as_str().to_string()]
    }

    pub const fn as_int(&self) -> i64
    {
        match self
        {
            Self::Highest => 0,
            Self::High => 1,
            Self::Medium => 2,
            Self::Low => 3,
            Self::Backlog => 4,
        }
    }

    pub const fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Highest => "Highest",
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
            Self::Backlog => "Backlog",
        }
    }
}

impl Default for TaskPriority
{
    fn default() -> Self { Self::Medium }
}

impl From<i64> for TaskPriority
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::Highest,
            1 => Self::High,
            2 => Self::Medium,
            3 => Self::Low,
            4 => Self::Backlog,
            _ => Self::default(),
        }
    }
}
