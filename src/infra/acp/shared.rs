use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use agent_client_protocol::v1::Responder;
use agent_client_protocol::v1::schema::{PermissionOptionKind, RequestPermissionRequest, RequestPermissionResponse};

use crate::core::agent::{Ask, Choice};

pub struct Pending {
    pub session: String,
    pub ask: Ask,
    pub responder: Responder<RequestPermissionResponse>,
}

#[derive(Default)]
pub struct Shared {
    owned: Mutex<HashSet<String>>,
    pending: Mutex<Vec<Pending>>,
    next: AtomicU64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Shared {
    pub fn owns(&self, id: &str) -> bool {
        lock(&self.owned).contains(id)
    }

    pub fn own(&self, id: &str) {
        lock(&self.owned).insert(id.to_owned());
    }

    pub fn release(&self, id: &str) {
        lock(&self.owned).remove(id);
        self.forget(id);
    }

    pub fn reset(&self) {
        lock(&self.owned).clear();
        lock(&self.pending).clear();
    }

    pub fn hold(&self, request: RequestPermissionRequest, responder: Responder<RequestPermissionResponse>) {
        let key = self.next.fetch_add(1, Ordering::Relaxed).to_string();
        let title = request.tool_call.fields.title.clone().unwrap_or_default();
        let choices = request
            .options
            .iter()
            .map(|option| Choice {
                id: option.option_id.to_string(),
                name: option.name.clone(),
                allow: matches!(option.kind, PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways),
            })
            .collect();
        let session = request.session_id.to_string();
        lock(&self.pending).push(Pending { session, ask: Ask { key, title, choices }, responder });
    }

    pub fn asks(&self, id: &str) -> Vec<Ask> {
        lock(&self.pending).iter().filter(|pending| pending.session == id).map(|pending| pending.ask.clone()).collect()
    }

    pub fn take(&self, id: &str, key: &str) -> Option<Pending> {
        let mut pending = lock(&self.pending);
        let index = pending.iter().position(|item| item.session == id && item.ask.key == key)?;
        Some(pending.remove(index))
    }

    pub fn forget(&self, id: &str) {
        lock(&self.pending).retain(|pending| pending.session != id);
    }
}
