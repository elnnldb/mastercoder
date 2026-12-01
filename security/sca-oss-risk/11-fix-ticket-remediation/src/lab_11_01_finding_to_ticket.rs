//! Lab 11-01 — Finding → ticket
//!
//! **WHY:** Remediation workflow starts from structured fix tickets.
//! **WORKED EXAMPLE:** CVE + package + version → title/body fields.
//! **HARD MODE:** Wipe; rebuild Ticket + finding_to_ticket.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub cve: String,
    pub package: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub title: String,
    pub body: String,
}

pub fn finding_to_ticket(f: &Finding) -> Ticket {
    Ticket {
        title: format!("Upgrade {} to remediate {}", f.package, f.cve),
        body: format!(
            "Component {}@{} is affected by {}. Plan an upgrade.",
            f.package, f.version, f.cve
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_fields() {
        let t = finding_to_ticket(&Finding {
            cve: "CVE-2024-1".into(),
            package: "lodash".into(),
            version: "4.17.20".into(),
        });
        assert!(t.title.contains("lodash"));
        assert!(t.title.contains("CVE-2024-1"));
        assert!(t.body.contains("4.17.20"));
    }
}
