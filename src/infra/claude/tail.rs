use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

pub trait Feed: Default {
    fn feed(&mut self, line: &str, at: u64);
}

#[derive(Default)]
pub struct Tail<T> {
    offset: u64,
    pub state: T,
}

impl<T: Feed> Tail<T> {
    pub fn advance(&mut self, path: &Path) {
        let Ok(mut file) = File::open(path) else { return };
        let len = file.metadata().map_or(0, |meta| meta.len());
        if len < self.offset {
            *self = Self::default();
        }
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
            let at = self.offset;
            self.offset += read as u64;
            if let Ok(line) = std::str::from_utf8(&bytes) {
                self.state.feed(line, at);
            }
        }
    }
}

pub fn line(path: &Path, at: u64) -> Option<String> {
    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::Start(at)).ok()?;
    let mut text = String::new();
    BufReader::new(file).read_line(&mut text).ok()?;
    Some(text)
}
