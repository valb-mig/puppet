use super::puppet::Puppet;

pub trait Source: Send + Sync {
    fn all(&self) -> Vec<Puppet>;
}
