use std::time::SystemTime;

pub struct Puppet {
    pub id: String,
    pub title: String,
    pub cwd: String,
    pub updated: SystemTime,
}
