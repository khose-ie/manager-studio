#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum TopicStatus
{
    ToDo,
    PrerequisiteNotReady,
    InProgress,
    Delay,
    Postponed,
    Blocked,
    Done,
    Canceled,
}

impl TopicStatus
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::ToDo => 0,
            Self::PrerequisiteNotReady => 1,
            Self::InProgress => 2,
            Self::Delay => 3,
            Self::Postponed => 4,
            Self::Blocked => 5,
            Self::Done => 6,
            Self::Canceled => 7,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::ToDo => "To Do",
            Self::PrerequisiteNotReady => "Prerequisite Not Ready",
            Self::InProgress => "In Progress",
            Self::Delay => "Delay",
            Self::Postponed => "Postponed",
            Self::Blocked => "Blocked",
            Self::Done => "Done",
            Self::Canceled => "Canceled",
        }
    }
}

impl Default for TopicStatus
{
    fn default() -> Self
    {
        Self::ToDo
    }
}
impl From<i64> for TopicStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::ToDo,
            1 => Self::PrerequisiteNotReady,
            2 => Self::InProgress,
            3 => Self::Delay,
            4 => Self::Postponed,
            5 => Self::Blocked,
            6 => Self::Done,
            7 => Self::Canceled,
            _ => Self::default(),
        }
    }
}

#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum TopicPriority
{
    Backlog,
    Low,
    Medium,
    High,
    Highest,
}

impl TopicPriority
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
            Self::Highest => "Highest",
        }
    }
}

impl Default for TopicPriority
{
    fn default() -> Self
    {
        Self::Medium
    }
}

impl From<i64> for TopicPriority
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
