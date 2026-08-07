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
    pub const fn num() -> usize { Self::Highest.as_int() as usize + 1 }

    pub fn itemize_text() -> [String; Self::num()]
    {
        [Self::Backlog.as_str().to_string(),
         Self::Low.as_str().to_string(),
         Self::Medium.as_str().to_string(),
         Self::High.as_str().to_string(),
         Self::Highest.as_str().to_string()]
    }

    pub const fn as_int(&self) -> i64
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

    pub const fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Backlog => "Backlog",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Highest => "Highest",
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
            0 => Self::Backlog,
            1 => Self::Low,
            2 => Self::Medium,
            3 => Self::High,
            4 => Self::Highest,
            _ => Self::default(),
        }
    }
}
