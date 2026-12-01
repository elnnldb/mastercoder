//! Lab 16-01 — VulnMechanism schema (catalog record)
//!
//! **WHY:** Assessment catalogs need a stable record: name, CWE, OWASP, mechanism,
//! detect checks, remediation — taxonomy for defenders, not attack strings.
//! **WORKED EXAMPLE:** validate required fields; reject incomplete rows.
//! **HARD MODE:** Wipe; rebuild schema + completeness gate.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

/// Single vulnerability / weakness *mechanism* for authorized assessment catalogs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VulnMechanism {
    pub id: &'static str,
    pub name: &'static str,
    pub cwe_id: &'static str,
    pub owasp: &'static str,
    pub mechanism: &'static str,
    pub detect_checks: &'static [&'static str],
    pub remediation: &'static str,
}

/// True when every required field is non-empty and at least one detect check exists.
pub fn mechanism_complete(m: &VulnMechanism) -> bool {
    !m.id.is_empty()
        && !m.name.is_empty()
        && !m.cwe_id.is_empty()
        && !m.owasp.is_empty()
        && !m.mechanism.is_empty()
        && !m.detect_checks.is_empty()
        && m.detect_checks.iter().all(|c| !c.is_empty())
        && !m.remediation.is_empty()
}

/// CWE ids should look like `CWE-89` (prefix + digits).
pub fn cwe_id_well_formed(cwe_id: &str) -> bool {
    let Some(rest) = cwe_id.strip_prefix("CWE-") else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
}

/// Example row used by later labs (injection class — SQL).
pub fn sample_sql_injection_class() -> VulnMechanism {
    VulnMechanism {
        id: "inj-sql",
        name: "SQL Injection (class)",
        cwe_id: "CWE-89",
        owasp: "A03:Injection",
        mechanism: "Untrusted input is concatenated into SQL statements or dynamic query builders without bind parameters.",
        detect_checks: &[
            "ORM/query sites use string concat or format! with request data",
            "No prepared-statement / bind-param policy on data-access layer",
            "Fixture queries show raw user fields in WHERE/ORDER BY clauses",
        ],
        remediation: "Use parameterized queries / ORM bind APIs; allowlist sort columns; never concatenate untrusted input into SQL.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_row_complete() {
        let m = sample_sql_injection_class();
        assert!(mechanism_complete(&m));
        assert!(cwe_id_well_formed(m.cwe_id));
        assert_eq!(m.owasp, "A03:Injection");
    }

    #[test]
    fn incomplete_missing_detect() {
        let m = VulnMechanism {
            id: "x",
            name: "X",
            cwe_id: "CWE-1",
            owasp: "A05",
            mechanism: "something",
            detect_checks: &[],
            remediation: "fix it",
        };
        assert!(!mechanism_complete(&m));
    }

    #[test]
    fn bad_cwe_rejected() {
        assert!(!cwe_id_well_formed("89"));
        assert!(!cwe_id_well_formed("CWE-"));
        assert!(!cwe_id_well_formed("CWE-abc"));
        assert!(cwe_id_well_formed("CWE-79"));
    }
}
