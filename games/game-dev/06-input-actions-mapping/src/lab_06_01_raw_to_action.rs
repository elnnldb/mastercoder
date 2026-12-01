//! Lab 06-01 — Raw key → Action
//!
//! **WHY:** Games bind hardware keys to semantic actions.
//! **WORKED EXAMPLE:** Mapping table lookup.
//! **HARD MODE:** Wipe; rebuild Action enum + map.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    W,
    A,
    S,
    D,
    Space,
    Escape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    MoveUp,
    MoveLeft,
    MoveDown,
    MoveRight,
    Jump,
    Pause,
}

pub fn default_map() -> Vec<(KeyCode, Action)> {
    vec![
        (KeyCode::W, Action::MoveUp),
        (KeyCode::A, Action::MoveLeft),
        (KeyCode::S, Action::MoveDown),
        (KeyCode::D, Action::MoveRight),
        (KeyCode::Space, Action::Jump),
        (KeyCode::Escape, Action::Pause),
    ]
}

pub fn action_for(map: &[(KeyCode, Action)], key: KeyCode) -> Option<Action> {
    map.iter().find(|(k, _)| *k == key).map(|(_, a)| *a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_wasd() {
        let m = default_map();
        assert_eq!(action_for(&m, KeyCode::W), Some(Action::MoveUp));
        assert_eq!(action_for(&m, KeyCode::Space), Some(Action::Jump));
    }
}
