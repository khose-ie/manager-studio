use crate::data::task::TaskColumnName;

pub enum TaskTrackableFields
{
    AssignMemberId,
    Priority,
    Status,
    DueDate,
}

impl TaskTrackableFields
{
    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::AssignMemberId => TaskColumnName::assignee(),
            Self::Priority => TaskColumnName::priority(),
            Self::Status => TaskColumnName::status(),
            Self::DueDate => TaskColumnName::due_date(),
        }
    }
}

impl From<&str> for TaskTrackableFields
{
    fn from(value: &str) -> Self
    {
        match value
        {
            v if v == TaskColumnName::assignee() => Self::AssignMemberId,
            v if v == TaskColumnName::priority() => Self::Priority,
            v if v == TaskColumnName::status() => Self::Status,
            v if v == TaskColumnName::due_date() => Self::DueDate,
            _ => Self::DueDate,
        }
    }
}
