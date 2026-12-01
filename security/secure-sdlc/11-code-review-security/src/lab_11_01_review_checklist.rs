//! Lab 11-01 — Security review checklist
//!
//! **WHY:** Code review security is a scored checklist, not vibes.
//! **WORKED EXAMPLE:** authz, secrets, injection, crypto items.
//! **HARD MODE:** Rebuild items from control names alone.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub id: &'static str,
    pub prompt: &'static str,
    pub weight: u32,
}

pub fn checklist() -> Vec<CheckItem> {
    vec![
        CheckItem {
            id: "AUTHZ",
            prompt: "Deny-by-default authz on every new route?",
            weight: 3,
        },
        CheckItem {
            id: "INJECTION",
            prompt: "Parameterized queries / no string-built commands?",
            weight: 3,
        },
        CheckItem {
            id: "SECRETS",
            prompt: "No secrets in source, logs, or fixtures?",
            weight: 3,
        },
        CheckItem {
            id: "CRYPTO",
            prompt: "Approved AEAD/KDF only; no ECB/MD5?",
            weight: 2,
        },
        CheckItem {
            id: "ERRORS",
            prompt: "Fail closed; no stack traces to clients?",
            weight: 1,
        },
    ]
}

pub fn item(id: &str) -> Option<CheckItem> {
    checklist().into_iter().find(|c| c.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_authz() {
        let c = item("AUTHZ").unwrap();
        assert_eq!(c.weight, 3);
    }

    #[test]
    fn five_items() {
        assert_eq!(checklist().len(), 5);
    }
}
