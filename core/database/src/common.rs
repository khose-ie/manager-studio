pub enum SqlRelation
{
    First,
    And,
    Or,
}

impl SqlRelation
{
    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::First => "",
            Self::And => "AND ",
            Self::Or => "OR ",
        }
    }
}

pub enum SqlComparation
{
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
}

impl SqlComparation
{
    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Equal => "=",
            Self::NotEqual => "!=",
            Self::GreaterThan => ">",
            Self::LessThan => "<",
            Self::GreaterOrEqual => ">=",
            Self::LessOrEqual => "<=",
        }
    }
}
