//! Lab 11-01 — ActivityPub Create / Note sketch
//!
//! **WHY:** Federation delivers Create activities wrapping Note objects (W3C).
//! **WORKED EXAMPLE:** Typed fields for type/actor/object/content with caps.
//! **HARD MODE:** Wipe; rebuild.

pub const MAX_CONTENT: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub attributed_to: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Create {
    pub id: String,
    pub actor: String,
    pub object: Note,
}

pub fn validate_create(c: &Create) -> bool {
    !c.id.is_empty()
        && !c.actor.is_empty()
        && !c.object.id.is_empty()
        && c.object.attributed_to == c.actor
        && !c.object.content.is_empty()
        && c.object.content.len() <= MAX_CONTENT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_note_ok() {
        let c = Create {
            id: "https://ex/act/1".into(),
            actor: "https://ex/users/a".into(),
            object: Note {
                id: "https://ex/note/1".into(),
                attributed_to: "https://ex/users/a".into(),
                content: "hi".into(),
            },
        };
        assert!(validate_create(&c));
    }

    #[test]
    fn actor_must_match_attribution() {
        let c = Create {
            id: "a".into(),
            actor: "actor-a".into(),
            object: Note {
                id: "n".into(),
                attributed_to: "actor-b".into(),
                content: "x".into(),
            },
        };
        assert!(!validate_create(&c));
    }
}
