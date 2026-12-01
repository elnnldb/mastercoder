//! Lab 15-01 — CVE intake normalize
//!
//! **WHY:** Vuln management starts by normalizing intake records for triage.
//! **WORKED EXAMPLE:** Parse CVE id + severity + affected package.
//! **HARD MODE:** Rebuild normalize from raw lines.
//! DEFENSIVE ONLY — respond phase.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intake {
    pub cve: String,
    pub package: String,
    pub severity: String,
}

/// Toy line: `CVE-YYYY-NNNN|pkg|severity`
pub fn parse_intake(line: &str) -> Option<Intake> {
    let mut parts = line.trim().split('|');
    let cve = parts.next()?.trim();
    let package = parts.next()?.trim();
    let severity = parts.next()?.trim().to_ascii_lowercase();
    if !cve.starts_with("CVE-") {
        return None;
    }
    Some(Intake {
        cve: cve.into(),
        package: package.into(),
        severity,
    })
}

pub fn parse_batch(doc: &str) -> Vec<Intake> {
    doc.lines().filter_map(parse_intake).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let i = parse_intake("CVE-2024-1234|serde|HIGH").unwrap();
        assert_eq!(i.cve, "CVE-2024-1234");
        assert_eq!(i.severity, "high");
    }

    #[test]
    fn batch() {
        let doc = "CVE-2024-1|a|low\nbad\nCVE-2024-2|b|critical\n";
        assert_eq!(parse_batch(doc).len(), 2);
    }
}
