//! Lab 02-01 — Chat roles (system / user / assistant / tool)
//!
//! **WHY:** Provider message schemas share role vocabulary (OpenAI / Anthropic concepts).
//! **WORKED EXAMPLE:** Typed Role + Message.
//! **HARD MODE:** Wipe; rebuild role parsing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

pub fn parse_role(s: &str) -> Option<Role> {
    match s {
        "system" => Some(Role::System),
        "user" => Some(Role::User),
        "assistant" => Some(Role::Assistant),
        "tool" => Some(Role::Tool),
        _ => None,
    }
}

pub fn role_name(r: Role) -> &'static str {
    match r {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_roles() {
        for r in [Role::System, Role::User, Role::Assistant, Role::Tool] {
            assert_eq!(parse_role(role_name(r)), Some(r));
        }
    }

    #[test]
    fn unknown_role() {
        assert!(parse_role("developer").is_none());
    }

    #[test]
    fn message_holds_content() {
        let m = Message {
            role: Role::User,
            content: "hi".into(),
        };
        assert_eq!(m.role, Role::User);
        assert_eq!(m.content, "hi");
    }
}
