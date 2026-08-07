#[derive(Debug)]
#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
pub enum TaskStatus
{
    New,
    NotReady,
    Discussing,
    ToDo,
    InProgress,
    Delayed,
    Blocked,
    Postponed,
    Canceled,
    Done,
}

impl TaskStatus
{
    pub const fn num() -> usize { Self::Done.as_int() as usize + 1 }

    pub fn itemize_text() -> [String; Self::num()]
    {
        [Self::New.as_str().to_string(),
         Self::NotReady.as_str().to_string(),
         Self::Discussing.as_str().to_string(),
         Self::ToDo.as_str().to_string(),
         Self::InProgress.as_str().to_string(),
         Self::Delayed.as_str().to_string(),
         Self::Blocked.as_str().to_string(),
         Self::Postponed.as_str().to_string(),
         Self::Canceled.as_str().to_string(),
         Self::Done.as_str().to_string()]
    }

    pub const fn as_int(&self) -> i64
    {
        match self
        {
            Self::New => 0,
            Self::NotReady => 1,
            Self::Discussing => 2,
            Self::ToDo => 3,
            Self::InProgress => 4,
            Self::Delayed => 5,
            Self::Blocked => 6,
            Self::Postponed => 7,
            Self::Canceled => 8,
            Self::Done => 9,
        }
    }

    pub const fn as_str(&self) -> &'static str
    {
        match self
        {
            Self::New => "New",
            Self::NotReady => "Not Ready",
            Self::Discussing => "Discussing",
            Self::ToDo => "To Do",
            Self::InProgress => "In Progress",
            Self::Delayed => "Delayed",
            Self::Blocked => "Blocked",
            Self::Postponed => "Postponed",
            Self::Canceled => "Canceled",
            Self::Done => "Done",
        }
    }
}

impl Default for TaskStatus
{
    fn default() -> Self { Self::New }
}
impl From<i64> for TaskStatus
{
    fn from(value: i64) -> Self
    {
        match value
        {
            0 => Self::New,
            1 => Self::NotReady,
            2 => Self::Discussing,
            3 => Self::ToDo,
            4 => Self::InProgress,
            5 => Self::Delayed,
            6 => Self::Blocked,
            7 => Self::Postponed,
            8 => Self::Canceled,
            9 => Self::Done,
            _ => Self::default(),
        }
    }
}
