use crate::core::puppet::State;

pub fn label(state: State) -> &'static str {
    match state {
        State::Stopped => "stopped",
        State::Idle => "idle",
        State::Busy => "busy",
    }
}
