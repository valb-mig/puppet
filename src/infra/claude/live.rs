use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::core::puppet::State;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    pid: u32,
    session_id: String,
    status: Option<String>,
}

pub fn states(dir: &Path) -> HashMap<String, State> {
    let Ok(files) = fs::read_dir(dir) else { return HashMap::new() };
    files
        .flatten()
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| serde_json::from_slice::<Entry>(&fs::read(path).ok()?).ok())
        .filter(|entry| Path::new(&format!("/proc/{}", entry.pid)).exists())
        .map(|entry| {
            let state = if entry.status.as_deref() == Some("busy") { State::Busy } else { State::Idle };
            (entry.session_id, state)
        })
        .collect()
}
