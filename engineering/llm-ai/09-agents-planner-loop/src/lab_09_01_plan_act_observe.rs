//! Lab 09-01 — Plan → act → observe state machine
//!
//! **WHY:** Agents loop through planning, tool acts, and observations.
//! **WORKED EXAMPLE:** Finite state machine transitions.
//! **HARD MODE:** Wipe; rebuild AgentState transitions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentState {
    Plan,
    Act,
    Observe,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    PlanReady,
    ActDone,
    ObserveDone { finished: bool },
}

pub fn transition(state: AgentState, event: Event) -> AgentState {
    match (state, event) {
        (AgentState::Plan, Event::PlanReady) => AgentState::Act,
        (AgentState::Act, Event::ActDone) => AgentState::Observe,
        (AgentState::Observe, Event::ObserveDone { finished: true }) => AgentState::Done,
        (AgentState::Observe, Event::ObserveDone { finished: false }) => AgentState::Plan,
        (s, _) => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_to_done() {
        let mut s = AgentState::Plan;
        s = transition(s, Event::PlanReady);
        assert_eq!(s, AgentState::Act);
        s = transition(s, Event::ActDone);
        assert_eq!(s, AgentState::Observe);
        s = transition(s, Event::ObserveDone { finished: true });
        assert_eq!(s, AgentState::Done);
    }

    #[test]
    fn loop_back_to_plan() {
        let s = transition(
            AgentState::Observe,
            Event::ObserveDone { finished: false },
        );
        assert_eq!(s, AgentState::Plan);
    }

    #[test]
    fn ignore_bad_event() {
        assert_eq!(
            transition(AgentState::Plan, Event::ActDone),
            AgentState::Plan
        );
    }
}
