#[derive(Clone, Copy)]
pub enum MemberStatus
{
    Available,
    Unavailable,
    Leaving,
}

impl MemberStatus
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::Available => 0,
            Self::Unavailable => 1,
            Self::Leaving => 2,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Available => "Available",
            Self::Unavailable => "Unavailable",
            Self::Leaving => "Leaving",
        }
    }
}

impl Default for MemberStatus
{
    fn default() -> Self
    {
        Self::Available
    }
}
impl From<i64> for MemberStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::Available,
            1 => Self::Unavailable,
            2 => Self::Leaving,
            _ => Self::default(),
        }
    }
}
