//! Lab 02-01 — ATT&CK tactic lookup
//!
//! **WHY:** Tactics are columns of the matrix — shared defender taxonomy.
//! **WORKED EXAMPLE:** Small embedded tactic table + lookup.
//! **HARD MODE:** Wipe; rebuild table + `tactic_name`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tactic {
    pub id: &'static str,
    pub name: &'static str,
}

pub const TACTICS: &[Tactic] = &[
    Tactic { id: "TA0001", name: "Initial Access" },
    Tactic { id: "TA0002", name: "Execution" },
    Tactic { id: "TA0003", name: "Persistence" },
    Tactic { id: "TA0004", name: "Privilege Escalation" },
    Tactic { id: "TA0005", name: "Defense Evasion" },
    Tactic { id: "TA0006", name: "Credential Access" },
    Tactic { id: "TA0007", name: "Discovery" },
    Tactic { id: "TA0008", name: "Lateral Movement" },
    Tactic { id: "TA0009", name: "Collection" },
    Tactic { id: "TA0010", name: "Exfiltration" },
    Tactic { id: "TA0011", name: "Command and Control" },
    Tactic { id: "TA0040", name: "Impact" },
];

pub fn tactic_name(id: &str) -> Option<&'static str> {
    TACTICS.iter().find(|t| t.id == id).map(|t| t.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_tactics() {
        assert_eq!(tactic_name("TA0001"), Some("Initial Access"));
        assert_eq!(tactic_name("TA0006"), Some("Credential Access"));
        assert_eq!(tactic_name("TA9999"), None);
    }

    #[test]
    fn table_nonempty() {
        assert!(TACTICS.len() >= 12);
    }
}
