#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum ActionStatus
{
    Open,
    Close,
    Canceled,
}

impl ActionStatus
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::Open => 0,
            Self::Close => 1,
            Self::Canceled => 2,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Open => "Open",
            Self::Close => "Close",
            Self::Canceled => "Canceled",
        }
    }
}

impl Default for ActionStatus
{
    fn default() -> Self { Self::Open }
}
impl From<i64> for ActionStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::Open,
            1 => Self::Close,
            2 => Self::Canceled,
            _ => Self::default(),
        }
    }
}
