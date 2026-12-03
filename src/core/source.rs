use super::chat::{Page, Picture};
use super::puppet::{Puppet, State};

pub trait Source: Send + Sync {
    fn all(&self) -> Vec<Puppet>;
    fn page(&self, id: &str, from: Option<usize>) -> Option<Page>;
    fn state(&self, id: &str) -> State;
    fn delete(&self, id: &str) -> bool;
    fn picture(&self, id: &str, key: &str) -> Option<Picture>;

    fn find(&self, id: &str) -> Option<Puppet> {
        self.all().into_iter().find(|puppet| puppet.id == id)
    }
}
