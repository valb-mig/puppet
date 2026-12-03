use super::chat::Page;
use super::puppet::Puppet;

pub trait Source: Send + Sync {
    fn all(&self) -> Vec<Puppet>;
    fn page(&self, id: &str, from: Option<usize>) -> Option<Page>;

    fn find(&self, id: &str) -> Option<Puppet> {
        self.all().into_iter().find(|puppet| puppet.id == id)
    }
}
