//! Lab 02-02 — Technique catalog under tactics
//!
//! **WHY:** Technique IDs label detection opportunities — not how to attack.
//! **WORKED EXAMPLE:** Filter techniques by tactic; validate ID shape.
//! **HARD MODE:** Wipe; rebuild catalog + filters.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Technique {
    pub id: &'static str,
    pub name: &'static str,
    pub tactic_id: &'static str,
}

/// Tiny illustrative subset — taxonomy fixtures, not an attack list.
pub const TECHNIQUES: &[Technique] = &[
    Technique { id: "T1566", name: "Phishing", tactic_id: "TA0001" },
    Technique { id: "T1078", name: "Valid Accounts", tactic_id: "TA0001" },
    Technique { id: "T1059", name: "Command and Scripting Interpreter", tactic_id: "TA0002" },
    Technique { id: "T1003", name: "OS Credential Dumping", tactic_id: "TA0006" },
    Technique { id: "T1021", name: "Remote Services", tactic_id: "TA0008" },
    Technique { id: "T1048", name: "Exfiltration Over Alternative Protocol", tactic_id: "TA0010" },
    Technique { id: "T1486", name: "Data Encrypted for Impact", tactic_id: "TA0040" },
];

pub fn techniques_for_tactic(tactic_id: &str) -> Vec<&'static Technique> {
    TECHNIQUES.iter().filter(|t| t.tactic_id == tactic_id).collect()
}

pub fn valid_technique_id(id: &str) -> bool {
    let b = id.as_bytes();
    if b.len() < 5 || b[0] != b'T' {
        return false;
    }
    let digits = &id[1..];
    let (num, rest) = match digits.find('.') {
        Some(i) => (&digits[..i], Some(&digits[i + 1..])),
        None => (digits, None),
    };
    if num.len() != 4 || !num.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if let Some(r) = rest {
        if r.len() != 3 || !r.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_tactic() {
        let ia = techniques_for_tactic("TA0001");
        assert_eq!(ia.len(), 2);
        assert!(ia.iter().any(|t| t.id == "T1566"));
    }

    #[test]
    fn tech_ids() {
        assert!(valid_technique_id("T1059"));
        assert!(valid_technique_id("T1059.001"));
        assert!(!valid_technique_id("X1059"));
        assert!(TECHNIQUES.iter().all(|t| valid_technique_id(t.id)));
    }
}
