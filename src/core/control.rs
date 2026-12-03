use super::agent::Agent;
use super::chat::Attachment;
use super::puppet::{Puppet, State};
use super::source::Source;

pub enum Refusal {
    Unknown,
    Elsewhere,
    Down,
}

fn reachable(source: &dyn Source, agent: &dyn Agent, id: &str) -> Result<Puppet, Refusal> {
    let puppet = source.find(id).ok_or(Refusal::Unknown)?;
    if puppet.state != State::Stopped && !agent.owns(id) {
        return Err(Refusal::Elsewhere);
    }
    Ok(puppet)
}

pub fn prompt(
    source: &dyn Source,
    agent: &dyn Agent,
    id: &str,
    text: String,
    attachments: Vec<Attachment>,
) -> Result<(), Refusal> {
    let puppet = reachable(source, agent, id)?;
    agent.prompt(&puppet, text, attachments).then_some(()).ok_or(Refusal::Down)
}

pub fn delete(source: &dyn Source, agent: &dyn Agent, id: &str) -> Result<(), Refusal> {
    let puppet = reachable(source, agent, id)?;
    if puppet.state == State::Busy {
        return Err(Refusal::Elsewhere);
    }
    source.delete(id).then_some(()).ok_or(Refusal::Unknown)
}
