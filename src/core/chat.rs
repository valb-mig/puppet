#[derive(Clone)]
pub enum Entry {
    Prompt(String),
    Reply(String),
    Tool { name: String, detail: String },
}

pub struct Page {
    pub start: usize,
    pub entries: Vec<Entry>,
}
