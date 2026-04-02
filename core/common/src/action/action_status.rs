use std::str::FromStr;

pub enum ActionStatus
{
    Open,
    Close,
}

impl ActionStatus
{
    pub fn as_str(&self) -> &str
    {
        match self
        {
            ActionStatus::Open => "open",
            ActionStatus::Close => "close",
        }
    }
}

impl Default for ActionStatus
{
    fn default() -> Self
    {
        ActionStatus::Open
    }
}

impl FromStr for ActionStatus
{
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err>
    {
        match s
        {
            "open" => Ok(ActionStatus::Open),
            "close" => Ok(ActionStatus::Close),
            _ => Err(()), // Return an error if the string does not match any variant
        }
    }
}

impl ToString for ActionStatus
{
    fn to_string(&self) -> String
    {
        self.as_str().to_string()
    }
}
