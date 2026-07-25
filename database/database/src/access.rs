use anyhow::Result;

pub trait DatabaseAccess
{
    fn new(path: &str) -> Result<Self>
        where Self: Sized;
}
