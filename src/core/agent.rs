use super::chat::Attachment;
use super::puppet::Puppet;

#[derive(Clone)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub allow: bool,
}

#[derive(Clone)]
pub struct Ask {
    pub key: String,
    pub title: String,
    pub choices: Vec<Choice>,
}

pub trait Agent: Send + Sync {
    fn owns(&self, id: &str) -> bool;
    fn create(&self, cwd: &str, text: String) -> Option<String>;
    fn prompt(&self, puppet: &Puppet, text: String, attachments: Vec<Attachment>) -> bool;
    fn stop(&self, id: &str);
    fn asks(&self, id: &str) -> Vec<Ask>;
    fn answer(&self, id: &str, key: &str, choice: &str) -> bool;
}
