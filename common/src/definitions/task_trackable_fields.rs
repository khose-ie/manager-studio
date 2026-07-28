use crate::data::TaskData;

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
            Self::AssignMemberId => TaskData::assign_member_id_name(),
            Self::Priority => TaskData::priority_name(),
            Self::Status => TaskData::status_name(),
            Self::DueDate => TaskData::due_date_name(),
        }
    }
}

impl From<&str> for TaskTrackableFields
{
    fn from(value: &str) -> Self
    {
        match value
        {
            v if v == TaskData::assign_member_id_name() => Self::AssignMemberId,
            v if v == TaskData::priority_name() => Self::Priority,
            v if v == TaskData::status_name() => Self::Status,
            v if v == TaskData::due_date_name() => Self::DueDate,
            _ => Self::DueDate,
        }
    }
}
