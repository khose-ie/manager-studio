#[derive(Clone, Copy)]
pub enum FeatureStatus
{
    New,
    Design,
    Ready,
    Implementing,
    ReadyForTest,
    Testing,
    Postponed,
    Blocked,
    Dropped,
    Done,
}

impl FeatureStatus
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::New => 0,
            Self::Design => 1,
            Self::Ready => 2,
            Self::Implementing => 3,
            Self::ReadyForTest => 4,
            Self::Testing => 5,
            Self::Postponed => 6,
            Self::Blocked => 7,
            Self::Dropped => 8,
            Self::Done => 9,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::New => "New",
            Self::Design => "Design",
            Self::Ready => "Ready",
            Self::Implementing => "Implementing",
            Self::ReadyForTest => "Ready For Test",
            Self::Testing => "Testing",
            Self::Postponed => "Postponed",
            Self::Blocked => "Blocked",
            Self::Dropped => "Dropped",
            Self::Done => "Done",
        }
    }
}

impl Default for FeatureStatus
{
    fn default() -> Self
    {
        Self::New
    }
}
impl From<i64> for FeatureStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::New,
            1 => Self::Design,
            2 => Self::Ready,
            3 => Self::Implementing,
            4 => Self::ReadyForTest,
            5 => Self::Testing,
            6 => Self::Postponed,
            7 => Self::Blocked,
            8 => Self::Dropped,
            9 => Self::Done,
            _ => Self::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum FeaturePriority
{
    Backlog,
    Low,
    Medium,
    High,
    Critical,
}

impl FeaturePriority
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

impl Default for FeaturePriority
{
    fn default() -> Self
    {
        Self::Medium
    }
}

impl From<i64> for FeaturePriority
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
