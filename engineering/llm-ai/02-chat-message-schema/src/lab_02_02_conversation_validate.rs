//! Lab 02-02 — Conversation order validate
//!
//! **WHY:** Tool results must follow assistant tool-calls; system usually first.
//! **WORKED EXAMPLE:** Structural conversation validator (fail-closed).
//! **HARD MODE:** Wipe; rebuild validate_conversation.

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
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvError {
    Empty,
    SystemNotFirst,
    ToolWithoutPriorAssistant,
    OrphanToolId,
}

pub fn validate_conversation(msgs: &[Message]) -> Result<(), ConvError> {
    if msgs.is_empty() {
        return Err(ConvError::Empty);
    }
    if let Some(first) = msgs.first() {
        if first.role == Role::System {
            // ok
        } else if msgs.iter().any(|m| m.role == Role::System) {
            return Err(ConvError::SystemNotFirst);
        }
    }
    let mut pending_tool_ids: Vec<String> = Vec::new();
    for m in msgs {
        match m.role {
            Role::Assistant => {
                if let Some(id) = &m.tool_call_id {
                    pending_tool_ids.push(id.clone());
                }
            }
            Role::Tool => {
                let Some(id) = &m.tool_call_id else {
                    return Err(ConvError::ToolWithoutPriorAssistant);
                };
                if let Some(pos) = pending_tool_ids.iter().position(|p| p == id) {
                    pending_tool_ids.remove(pos);
                } else if pending_tool_ids.is_empty() {
                    return Err(ConvError::ToolWithoutPriorAssistant);
                } else {
                    return Err(ConvError::OrphanToolId);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(role: Role, content: &str, tool_call_id: Option<&str>) -> Message {
        Message {
            role,
            content: content.into(),
            tool_call_id: tool_call_id.map(str::to_string),
        }
    }

    #[test]
    fn empty_fails() {
        assert_eq!(validate_conversation(&[]), Err(ConvError::Empty));
    }

    #[test]
    fn system_must_be_first_if_present() {
        let bad = vec![
            msg(Role::User, "hi", None),
            msg(Role::System, "rules", None),
        ];
        assert_eq!(validate_conversation(&bad), Err(ConvError::SystemNotFirst));
    }

    #[test]
    fn tool_needs_assistant_call() {
        let ok = vec![
            msg(Role::System, "s", None),
            msg(Role::User, "u", None),
            msg(Role::Assistant, "call", Some("t1")),
            msg(Role::Tool, "result", Some("t1")),
        ];
        assert!(validate_conversation(&ok).is_ok());
        let bad = vec![msg(Role::Tool, "x", Some("t1"))];
        assert_eq!(
            validate_conversation(&bad),
            Err(ConvError::ToolWithoutPriorAssistant)
        );
    }
}
