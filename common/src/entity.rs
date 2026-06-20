#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub struct Entity
{
    pub entity_type: i64,
    pub id: i64,
}
pub enum LinkRelation
{
    Relate,
    Duplicate,
    Reference,
    Replace,
}

impl LinkRelation
{
    pub fn as_int(&self) -> i64
    {
        match self
        {
            Self::Relate => 0,
            Self::Duplicate => 1,
            Self::Reference => 2,
            Self::Replace => 3,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::Relate => "Relate",
            Self::Duplicate => "Duplicate",
            Self::Reference => "Reference",
            Self::Replace => "Replace",
        }
    }
}

impl Default for LinkRelation
{
    fn default() -> Self { Self::Relate }
}
impl From<i64> for LinkRelation
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::Relate,
            1 => Self::Duplicate,
            2 => Self::Reference,
            3 => Self::Replace,
            _ => Self::default(),
        }
    }
}
