use serde::Deserialize;

use super::tail::Feed;

#[derive(Default)]
pub struct Scan {
    cwd: Option<String>,
    title: Option<String>,
    prompt: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    cwd: Option<String>,
    ai_title: Option<String>,
    last_prompt: Option<String>,
}

impl Scan {
    pub fn cwd(&self) -> Option<String> {
        self.cwd.clone()
    }

    pub fn title(&self) -> String {
        self.title.clone().or_else(|| self.prompt.clone()).unwrap_or_default()
    }
}

impl Feed for Scan {
    fn feed(&mut self, text: &str, _: u64) {
        let wanted = (self.cwd.is_none() && text.contains("\"cwd\""))
            || text.contains("\"aiTitle\"")
            || text.contains("\"lastPrompt\"");
        if !wanted {
            return;
        }
        let Ok(line) = serde_json::from_str::<Line>(text) else { return };
        self.cwd = self.cwd.take().or(line.cwd);
        self.title = line.ai_title.or(self.title.take());
        self.prompt = line.last_prompt.or(self.prompt.take());
    }
}
