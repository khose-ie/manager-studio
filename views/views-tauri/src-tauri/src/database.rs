use std::sync::Mutex;
use manager_studio_database::Database;

pub type DatabaseState = Mutex<Database>;
