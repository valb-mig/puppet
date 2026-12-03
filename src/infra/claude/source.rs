use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use super::chat::Chat;
use super::scan::Scan;
use super::tail::{self, Tail};
use super::{live, picture};
use crate::core::chat::{Page, Picture};
use crate::core::puppet::{Puppet, State};
use crate::core::source::Source as Port;

pub struct Source {
    config: PathBuf,
    scans: Mutex<HashMap<PathBuf, Tail<Scan>>>,
    chats: Mutex<HashMap<PathBuf, Tail<Chat>>>,
}

impl Source {
    pub fn local() -> Self {
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let config = env::var_os("CLAUDE_CONFIG_DIR").map_or_else(|| home.join(".claude"), PathBuf::from);
        Self { config, scans: Mutex::default(), chats: Mutex::default() }
    }

    fn files(&self) -> Vec<PathBuf> {
        let Ok(dirs) = fs::read_dir(self.config.join("projects")) else { return Vec::new() };
        dirs.flatten()
            .filter_map(|dir| fs::read_dir(dir.path()).ok())
            .flat_map(|files| files.flatten().map(|file| file.path()))
            .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
            .collect()
    }

    fn file(&self, id: &str) -> Option<PathBuf> {
        self.files().into_iter().find(|path| path.file_stem().is_some_and(|stem| stem == id))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Port for Source {
    fn all(&self) -> Vec<Puppet> {
        let files = self.files();
        let states = live::states(&self.config.join("sessions"));
        let mut scans = lock(&self.scans);
        scans.retain(|path, _| files.contains(path));
        files
            .into_iter()
            .filter_map(|path| {
                let meta = fs::metadata(&path).ok()?;
                let tail = scans.entry(path.clone()).or_default();
                tail.advance(&path);
                let id = path.file_stem()?.to_string_lossy().into_owned();
                Some(Puppet {
                    state: states.get(&id).copied().unwrap_or(State::Stopped),
                    title: tail.state.title(),
                    cwd: tail.state.cwd()?,
                    updated: meta.modified().ok()?,
                    id,
                })
            })
            .collect()
    }

    fn page(&self, id: &str, from: Option<usize>) -> Option<Page> {
        let path = self.file(id)?;
        let mut chats = lock(&self.chats);
        let tail = chats.entry(path.clone()).or_default();
        tail.advance(&path);
        Some(tail.state.page(from))
    }

    fn state(&self, id: &str) -> State {
        live::states(&self.config.join("sessions")).remove(id).unwrap_or(State::Stopped)
    }

    fn delete(&self, id: &str) -> bool {
        let Some(path) = self.file(id) else { return false };
        if fs::remove_file(&path).is_err() {
            return false;
        }
        let _ = fs::remove_dir_all(path.with_extension(""));
        lock(&self.scans).remove(&path);
        lock(&self.chats).remove(&path);
        true
    }

    fn picture(&self, id: &str, key: &str) -> Option<Picture> {
        let (at, nth) = key.split_once('-')?;
        let line = tail::line(&self.file(id)?, at.parse().ok()?)?;
        picture::extract(&line, nth.parse().ok()?)
    }
}
