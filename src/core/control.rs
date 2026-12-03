use super::agent::Agent;
use super::puppet::State;
use super::source::Source;

pub enum Refusal {
    Unknown,
    Elsewhere,
    Down,
}

pub fn prompt(source: &dyn Source, agent: &dyn Agent, id: &str, text: String) -> Result<(), Refusal> {
    let puppet = source.find(id).ok_or(Refusal::Unknown)?;
    if puppet.state != State::Stopped && !agent.owns(id) {
        return Err(Refusal::Elsewhere);
    }
    agent.prompt(&puppet, text).then_some(()).ok_or(Refusal::Down)
}
