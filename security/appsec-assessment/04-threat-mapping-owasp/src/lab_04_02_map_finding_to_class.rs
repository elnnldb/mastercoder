//! Lab 04-02 — Map findings to OWASP classes
//!
//! **WHY:** Normalize assessment notes into a remediation taxonomy.
//! **WORKED EXAMPLE:** keyword → OwaspClass (missing headers → A05, IDOR → A01).
//! **HARD MODE:** Wipe; rebuild keyword mapper.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_04_01_owasp_class_catalog::OwaspClass;

pub fn map_finding_note(note: &str) -> Option<OwaspClass> {
    let n = note.to_lowercase();
    if n.contains("idor") || n.contains("access control") || n.contains("authz") {
        Some(OwaspClass::A01BrokenAccessControl)
    } else if n.contains("tls") || n.contains("weak cipher") || n.contains("plaintext secret") {
        Some(OwaspClass::A02CryptographicFailures)
    } else if n.contains("sql") || n.contains("command injection") || n.contains("unparameterized") {
        Some(OwaspClass::A03Injection)
    } else if n.contains("missing header")
        || n.contains("verbose error")
        || n.contains("misconfig")
    {
        Some(OwaspClass::A05SecurityMisconfiguration)
    } else if n.contains("outdated dependency") || n.contains("cve in component") {
        Some(OwaspClass::A06VulnerableComponents)
    } else if n.contains("session fixation") || n.contains("weak password policy") {
        Some(OwaspClass::A07AuthFailures)
    } else if n.contains("unsigned release") || n.contains("ci integrity") {
        Some(OwaspClass::A08IntegrityFailures)
    } else if n.contains("no audit log") || n.contains("missing alert") {
        Some(OwaspClass::A09LoggingFailures)
    } else if n.contains("ssrf") || n.contains("url fetch") {
        Some(OwaspClass::A10Ssrf)
    } else if n.contains("abuse case") || n.contains("insecure design") {
        Some(OwaspClass::A04InsecureDesign)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_missing_header() {
        assert_eq!(
            map_finding_note("Missing header: Content-Security-Policy"),
            Some(OwaspClass::A05SecurityMisconfiguration)
        );
    }

    #[test]
    fn maps_idor() {
        assert_eq!(
            map_finding_note("Possible IDOR on /users/{id}"),
            Some(OwaspClass::A01BrokenAccessControl)
        );
    }

    #[test]
    fn unknown_none() {
        assert_eq!(map_finding_note("cosmetic typo in footer"), None);
    }
}
