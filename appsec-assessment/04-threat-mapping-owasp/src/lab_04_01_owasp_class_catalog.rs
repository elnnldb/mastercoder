//! Lab 04-01 — OWASP class catalog (taxonomy)
//!
//! **WHY:** Findings map to OWASP classes for remediation planning — taxonomy, not exploits.
//! **WORKED EXAMPLE:** catalog A01–A10 with short remediation hints.
//! **HARD MODE:** Wipe; rebuild catalog + lookup.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OwaspClass {
    A01BrokenAccessControl,
    A02CryptographicFailures,
    A03Injection,
    A04InsecureDesign,
    A05SecurityMisconfiguration,
    A06VulnerableComponents,
    A07AuthFailures,
    A08IntegrityFailures,
    A09LoggingFailures,
    A10Ssrf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassEntry {
    pub class: OwaspClass,
    pub code: &'static str,
    pub title: &'static str,
    pub remediation_hint: &'static str,
}

pub fn catalog() -> Vec<ClassEntry> {
    vec![
        ClassEntry {
            class: OwaspClass::A01BrokenAccessControl,
            code: "A01",
            title: "Broken Access Control",
            remediation_hint: "Enforce deny-by-default authz on every object/action",
        },
        ClassEntry {
            class: OwaspClass::A02CryptographicFailures,
            code: "A02",
            title: "Cryptographic Failures",
            remediation_hint: "Use vetted libraries; protect data in transit and at rest",
        },
        ClassEntry {
            class: OwaspClass::A03Injection,
            code: "A03",
            title: "Injection",
            remediation_hint: "Parameterized APIs + allowlists; never concatenate untrusted input",
        },
        ClassEntry {
            class: OwaspClass::A04InsecureDesign,
            code: "A04",
            title: "Insecure Design",
            remediation_hint: "Threat-model features; add abuse-case controls early",
        },
        ClassEntry {
            class: OwaspClass::A05SecurityMisconfiguration,
            code: "A05",
            title: "Security Misconfiguration",
            remediation_hint: "Harden defaults; remove verbose errors; set security headers",
        },
        ClassEntry {
            class: OwaspClass::A06VulnerableComponents,
            code: "A06",
            title: "Vulnerable and Outdated Components",
            remediation_hint: "SBOM + patch SLA for known-vulnerable deps",
        },
        ClassEntry {
            class: OwaspClass::A07AuthFailures,
            code: "A07",
            title: "Identification and Authentication Failures",
            remediation_hint: "MFA, secure session handling, lockout/rate limits",
        },
        ClassEntry {
            class: OwaspClass::A08IntegrityFailures,
            code: "A08",
            title: "Software and Data Integrity Failures",
            remediation_hint: "Signed updates; verify CI artifacts; protect pipelines",
        },
        ClassEntry {
            class: OwaspClass::A09LoggingFailures,
            code: "A09",
            title: "Security Logging and Monitoring Failures",
            remediation_hint: "Audit authz denials; alert on anomalies; retain evidence",
        },
        ClassEntry {
            class: OwaspClass::A10Ssrf,
            code: "A10",
            title: "Server-Side Request Forgery",
            remediation_hint: "Allowlist egress destinations; block link-local/metadata ranges",
        },
    ]
}

pub fn by_code(code: &str) -> Option<ClassEntry> {
    catalog().into_iter().find(|e| e.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_classes() {
        assert_eq!(catalog().len(), 10);
    }

    #[test]
    fn a01_lookup() {
        let e = by_code("A01").unwrap();
        assert_eq!(e.class, OwaspClass::A01BrokenAccessControl);
        assert!(e.remediation_hint.contains("deny-by-default"));
    }
}
