use super::chat::Page;
use super::puppet::Puppet;

pub trait Source: Send + Sync {
    fn all(&self) -> Vec<Puppet>;
    fn page(&self, id: &str, from: Option<usize>) -> Option<Page>;
}
