use std::path::Path;
use std::sync::Arc;

use agent_client_protocol::v1::schema::{
    ContentBlock, ImageContent, PermissionOptionId, RequestPermissionOutcome, RequestPermissionResponse,
    SelectedPermissionOutcome, TextContent,
};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;

use super::link::{self, Command};
use super::shared::Shared;
use crate::core::agent::{Agent as Port, Ask};
use crate::core::chat::Attachment;
use crate::core::puppet::Puppet;

pub struct Agent {
    tx: UnboundedSender<Command>,
    shared: Arc<Shared>,
}

impl Agent {
    pub fn spawn(command: String) -> Self {
        let (tx, rx) = unbounded_channel();
        let shared = Arc::new(Shared::default());
        tokio::spawn(link::run(command, rx, shared.clone()));
        Self { tx, shared }
    }
}

fn blocks(text: String, attachments: Vec<Attachment>) -> Vec<ContentBlock> {
    let images = attachments.into_iter().map(|image| ContentBlock::Image(ImageContent::new(image.data, image.mime)));
    let text = (!text.trim().is_empty()).then(|| ContentBlock::Text(TextContent::new(text)));
    images.chain(text).collect()
}

impl Port for Agent {
    fn owns(&self, id: &str) -> bool {
        self.shared.owns(id)
    }

    fn create(&self, cwd: &str, text: String) -> Option<String> {
        if !Path::new(cwd).is_dir() {
            return None;
        }
        let (reply, rx) = oneshot::channel();
        self.tx.send(Command::Create { cwd: cwd.to_owned(), blocks: blocks(text, Vec::new()), reply }).ok()?;
        rx.blocking_recv().ok().flatten()
    }

    fn prompt(&self, puppet: &Puppet, text: String, attachments: Vec<Attachment>) -> bool {
        let command =
            Command::Prompt { id: puppet.id.clone(), cwd: puppet.cwd.clone(), blocks: blocks(text, attachments) };
        self.tx.send(command).is_ok()
    }

    fn stop(&self, id: &str) {
        let _ = self.tx.send(Command::Stop { id: id.to_owned() });
    }

    fn asks(&self, id: &str) -> Vec<Ask> {
        self.shared.asks(id)
    }

    fn answer(&self, id: &str, key: &str, choice: &str) -> bool {
        let Some(pending) = self.shared.take(id, key) else { return false };
        let outcome = SelectedPermissionOutcome::new(PermissionOptionId::new(choice.to_owned()));
        let response = RequestPermissionResponse::new(RequestPermissionOutcome::Selected(outcome));
        pending.responder.respond(response).is_ok()
    }
}
