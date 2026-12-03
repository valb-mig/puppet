use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Deserialize;

use crate::core::puppet::Puppet;
use crate::core::source::Source as Port;

#[derive(Default)]
struct Scan {
    offset: u64,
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
    fn advance(&mut self, path: &Path) {
        let Ok(mut file) = File::open(path) else { return };
        if file.seek(SeekFrom::Start(self.offset)).is_err() {
            return;
        }
        let mut reader = BufReader::new(file);
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            let Ok(read) = reader.read_until(b'\n', &mut bytes) else { return };
            if read == 0 || bytes.last() != Some(&b'\n') {
                return;
            }
            self.offset += read as u64;
            self.note(&bytes);
        }
    }

    fn note(&mut self, bytes: &[u8]) {
        let Ok(text) = std::str::from_utf8(bytes) else { return };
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

pub struct Source {
    root: PathBuf,
    scans: Mutex<HashMap<PathBuf, Scan>>,
}

impl Source {
    pub fn local() -> Self {
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let config = env::var_os("CLAUDE_CONFIG_DIR").map_or_else(|| home.join(".claude"), PathBuf::from);
        Self { root: config.join("projects"), scans: Mutex::default() }
    }

    fn files(&self) -> Vec<PathBuf> {
        let Ok(dirs) = fs::read_dir(&self.root) else { return Vec::new() };
        dirs.flatten()
            .filter_map(|dir| fs::read_dir(dir.path()).ok())
            .flat_map(|files| files.flatten().map(|file| file.path()))
            .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
            .collect()
    }
}

impl Port for Source {
    fn all(&self) -> Vec<Puppet> {
        let files = self.files();
        let mut scans = self.scans.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        scans.retain(|path, _| files.contains(path));
        files
            .into_iter()
            .filter_map(|path| {
                let meta = fs::metadata(&path).ok()?;
                let scan = scans.entry(path.clone()).or_default();
                if meta.len() < scan.offset {
                    *scan = Scan::default();
                }
                scan.advance(&path);
                Some(Puppet {
                    id: path.file_stem()?.to_string_lossy().into_owned(),
                    title: scan.title.clone().or_else(|| scan.prompt.clone()).unwrap_or_default(),
                    cwd: scan.cwd.clone()?,
                    updated: meta.modified().ok()?,
                })
            })
            .collect()
    }
}
