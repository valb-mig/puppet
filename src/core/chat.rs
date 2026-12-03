#[derive(Clone)]
pub enum Entry {
    Prompt { text: String, images: Vec<String> },
    Reply(String),
    Tool { name: String, detail: String },
    Media(Vec<String>),
}

pub struct Page {
    pub start: usize,
    pub entries: Vec<Entry>,
}

pub struct Picture {
    pub mime: String,
    pub bytes: Vec<u8>,
}

pub struct Attachment {
    pub mime: String,
    pub data: String,
}
