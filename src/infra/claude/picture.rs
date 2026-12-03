use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::core::chat::Picture;

#[derive(Deserialize)]
struct Line {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    content: Vec<Block>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Block {
    Image {
        source: Source,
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
    Image {
        source: Source,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Source {
    media_type: Option<String>,
    data: Option<String>,
}

pub fn extract(text: &str, nth: usize) -> Option<Picture> {
    let line: Line = serde_json::from_str(text).ok()?;
    let source = line
        .message
        .content
        .into_iter()
        .flat_map(|block| match block {
            Block::Image { source } => vec![source],
            Block::ToolResult { content: Inner::Blocks(pieces) } => pieces
                .into_iter()
                .filter_map(|piece| match piece {
                    Piece::Image { source } => Some(source),
                    Piece::Other => None,
                })
                .collect(),
            _ => Vec::new(),
        })
        .nth(nth)?;
    Some(Picture { mime: source.media_type?, bytes: STANDARD.decode(source.data?).ok()? })
}
