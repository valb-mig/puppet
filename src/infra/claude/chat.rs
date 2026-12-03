use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use super::tail::Feed;
use crate::core::chat::{Entry, Page};

const LIMIT: usize = 300;
const DETAIL: usize = 200;
const KEYS: [&str; 9] = ["description", "command", "file_path", "path", "pattern", "query", "url", "skill", "prompt"];

#[derive(Default)]
pub struct Chat {
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    is_meta: bool,
    #[serde(default)]
    is_sidechain: bool,
    #[serde(default)]
    is_compact_summary: bool,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    content: Content,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Content {
    Text(String),
    Blocks(Vec<Block>),
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Block {
    Text {
        text: String,
    },
    Image {},
    ToolUse {
        name: String,
        input: Value,
    },
    ToolResult {
        #[serde(default)]
        content: Inner,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Inner {
    Blocks(Vec<Piece>),
    Other(IgnoredAny),
}

impl Default for Inner {
    fn default() -> Self {
        Self::Blocks(Vec::new())
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Piece {
    Image {},
    #[serde(other)]
    Other,
}

impl Chat {
    pub fn page(&self, from: Option<usize>) -> Page {
        let len = self.entries.len();
        let start = from.unwrap_or(len.saturating_sub(LIMIT)).min(len);
        Page { start, entries: self.entries[start..].to_vec() }
    }

    fn prompt(&mut self, content: Content, at: u64) {
        let mut texts = Vec::new();
        let mut images = Vec::new();
        let mut media = Vec::new();
        let mut nth = 0;
        let mut key = || {
            nth += 1;
            format!("{at}-{}", nth - 1)
        };
        match content {
            Content::Text(text) => texts.push(text),
            Content::Blocks(blocks) => {
                for block in blocks {
                    match block {
                        Block::Text { text } => texts.push(text),
                        Block::Image {} => images.push(key()),
                        Block::ToolResult { content: Inner::Blocks(pieces) } => {
                            media.extend(pieces.into_iter().filter(|piece| matches!(piece, Piece::Image {})).map(|_| key()));
                        }
                        _ => {}
                    }
                }
            }
        }
        match spoken(&texts.join("\n")) {
            Some(text) => self.entries.push(Entry::Prompt { text, images }),
            None if !images.is_empty() => self.entries.push(Entry::Prompt { text: String::new(), images }),
            None => {}
        }
        if !media.is_empty() {
            self.entries.push(Entry::Media(media));
        }
    }

    fn reply(&mut self, content: Content) {
        let Content::Blocks(blocks) = content else { return };
        for block in blocks {
            match block {
                Block::Text { text } if !text.trim().is_empty() => self.entries.push(Entry::Reply(text)),
                Block::ToolUse { name, input } => self.entries.push(Entry::Tool { detail: detail(&input), name }),
                _ => {}
            }
        }
    }
}

impl Feed for Chat {
    fn feed(&mut self, text: &str, at: u64) {
        if !text.contains("\"type\":\"user\"") && !text.contains("\"type\":\"assistant\"") {
            return;
        }
        let Ok(line) = serde_json::from_str::<Line>(text) else { return };
        if line.is_meta || line.is_sidechain || line.is_compact_summary {
            return;
        }
        let Some(message) = line.message else { return };
        match line.kind.as_str() {
            "user" => self.prompt(message.content, at),
            "assistant" => self.reply(message.content),
            _ => {}
        }
    }
}

fn spoken(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(name) = between(text, "command-name") {
        let args = between(text, "command-args").unwrap_or_default();
        return Some(format!("{name} {args}").trim().to_owned());
    }
    (!text.is_empty() && !text.starts_with('<')).then(|| text.to_owned())
}

fn between<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&format!("</{tag}>"))? + start;
    Some(text[start..end].trim())
}

fn detail(input: &Value) -> String {
    let text = KEYS.iter().find_map(|key| input.get(key)?.as_str()).unwrap_or_default();
    text.lines().next().unwrap_or_default().chars().take(DETAIL).collect()
}
