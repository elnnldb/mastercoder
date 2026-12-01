//! Lab 14-02 — Mandatory audit event
//!
//! **WHY:** Every break-glass grant must produce an immutable audit record.
//! **WORKED EXAMPLE:** grant_with_audit returns access only with AuditEvent.
//! **HARD MODE:** Wipe; rebuild so access is inseparable from audit emit.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    pub kind: String,
    pub ticket_id: String,
    pub actor: String,
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakGlassGrant {
    pub path: String,
    pub audit: AuditEvent,
}

pub fn grant_with_audit(path: &str, ticket_id: &str, actor: &str, at: u64) -> BreakGlassGrant {
    BreakGlassGrant {
        path: path.into(),
        audit: AuditEvent {
            kind: "break_glass_grant".into(),
            ticket_id: ticket_id.into(),
            actor: actor.into(),
            at,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_always_audited() {
        let g = grant_with_audit("secret/prod/root", "INC-9", "oncall", 123);
        assert_eq!(g.audit.kind, "break_glass_grant");
        assert_eq!(g.audit.ticket_id, "INC-9");
        assert!(!g.path.is_empty());
    }
}
