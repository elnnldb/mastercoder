//! Lab 09-02 — State transitions
//!
//! **WHY:** Animation FSMs switch clips on conditions.
//! **WORKED EXAMPLE:** Transition table + tick.
//! **HARD MODE:** Wipe; rebuild FSM.

use crate::lab_09_01_clip_states::ClipId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    StartMove,
    StopMove,
    JumpPressed,
    Landed,
}

#[derive(Debug, Clone, Copy)]
pub struct Transition {
    pub from: ClipId,
    pub to: ClipId,
    pub on: Trigger,
}

#[derive(Debug, Clone)]
pub struct AnimFsm {
    pub current: ClipId,
    pub transitions: Vec<Transition>,
}

impl AnimFsm {
    pub fn fire(&mut self, trigger: Trigger) -> bool {
        if let Some(t) = self
            .transitions
            .iter()
            .find(|t| t.from == self.current && t.on == trigger)
        {
            self.current = t.to;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_walk_jump() {
        let mut fsm = AnimFsm {
            current: ClipId::Idle,
            transitions: vec![
                Transition {
                    from: ClipId::Idle,
                    to: ClipId::Walk,
                    on: Trigger::StartMove,
                },
                Transition {
                    from: ClipId::Walk,
                    to: ClipId::Idle,
                    on: Trigger::StopMove,
                },
                Transition {
                    from: ClipId::Idle,
                    to: ClipId::Jump,
                    on: Trigger::JumpPressed,
                },
                Transition {
                    from: ClipId::Walk,
                    to: ClipId::Jump,
                    on: Trigger::JumpPressed,
                },
                Transition {
                    from: ClipId::Jump,
                    to: ClipId::Idle,
                    on: Trigger::Landed,
                },
            ],
        };
        assert!(fsm.fire(Trigger::StartMove));
        assert_eq!(fsm.current, ClipId::Walk);
        assert!(fsm.fire(Trigger::JumpPressed));
        assert_eq!(fsm.current, ClipId::Jump);
        assert!(fsm.fire(Trigger::Landed));
        assert_eq!(fsm.current, ClipId::Idle);
    }
}
