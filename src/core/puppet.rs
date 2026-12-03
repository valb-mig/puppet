use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Stopped,
    Idle,
    Busy,
}

pub struct Puppet {
    pub id: String,
    pub title: String,
    pub cwd: String,
    pub updated: SystemTime,
    pub state: State,
}
