//! Lab 16-02 — Injection family + XSS types (catalog entries)
//!
//! **WHY:** Injection and XSS are *classes/types* for remediation mapping — not payload labs.
//! **WORKED EXAMPLE:** SQL/command/LDAP/template injection + reflected/stored/DOM XSS rows.
//! **HARD MODE:** Wipe; rebuild family catalog + filter helpers.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use crate::lab_16_01_vuln_mechanism_schema::{mechanism_complete, VulnMechanism};

pub fn injection_and_xss_catalog() -> Vec<VulnMechanism> {
    vec![
        VulnMechanism {
            id: "inj-sql",
            name: "SQL Injection (class)",
            cwe_id: "CWE-89",
            owasp: "A03:Injection",
            mechanism: "Untrusted input reaches SQL construction without bind parameters.",
            detect_checks: &[
                "Query builders concatenate request fields into SQL text",
                "Dynamic ORDER BY / table names not allowlisted",
                "Data-access review finds no prepared-statement standard",
            ],
            remediation: "Parameterized queries; allowlist identifiers; centralize data access.",
        },
        VulnMechanism {
            id: "inj-command",
            name: "OS Command Injection (class)",
            cwe_id: "CWE-78",
            owasp: "A03:Injection",
            mechanism: "Untrusted input is passed to a shell or process argv without strict allowlisting.",
            detect_checks: &[
                "App spawns shell with formatted user strings",
                "No allowlist of permitted commands/args in fixtures",
                "Subprocess wrappers accept free-form path/name from request",
            ],
            remediation: "Avoid shell; use argv arrays; allowlist commands and arguments.",
        },
        VulnMechanism {
            id: "inj-ldap",
            name: "LDAP Injection (class)",
            cwe_id: "CWE-90",
            owasp: "A03:Injection",
            mechanism: "Untrusted input is concatenated into LDAP filters without escaping/binding.",
            detect_checks: &[
                "Directory lookup builds filters with raw user fields",
                "No LDAP escape helper on filter construction sites",
                "Auth/search fixtures show filter strings with interpolated input",
            ],
            remediation: "Escape LDAP filter specials; use APIs that bind filter components.",
        },
        VulnMechanism {
            id: "inj-template",
            name: "Template Injection (class)",
            cwe_id: "CWE-1336",
            owasp: "A03:Injection",
            mechanism: "Untrusted input is evaluated as a server-side template expression.",
            detect_checks: &[
                "User content fed into template engines with expression evaluation enabled",
                "No sandbox / expression-disable flag on render path",
                "Fixtures render request body as template source",
            ],
            remediation: "Never evaluate user content as templates; use logic-less templates; sandbox if unavoidable.",
        },
        VulnMechanism {
            id: "xss-reflected",
            name: "Reflected XSS (type)",
            cwe_id: "CWE-79",
            owasp: "A03:Injection",
            mechanism: "Request parameters are echoed into HTML responses without contextual encoding.",
            detect_checks: &[
                "Response fixtures echo query/body fields into HTML",
                "Sink lacks declared HTML/attr encoder (see module 08)",
                "CSP / Trusted Types not present on sensitive pages",
            ],
            remediation: "Contextual output encoding; CSP; avoid reflecting untrusted HTML.",
        },
        VulnMechanism {
            id: "xss-stored",
            name: "Stored XSS (type)",
            cwe_id: "CWE-79",
            owasp: "A03:Injection",
            mechanism: "Persisted untrusted content is later rendered into HTML without encoding.",
            detect_checks: &[
                "Stored fields (bio, comments) render as raw HTML in fixtures",
                "No sanitize-on-write or encode-on-read policy documented",
                "Admin/preview views skip the same encoder as public views",
            ],
            remediation: "Encode on output; sanitize only with vetted libraries when rich text is required.",
        },
        VulnMechanism {
            id: "xss-dom",
            name: "DOM XSS (type)",
            cwe_id: "CWE-79",
            owasp: "A03:Injection",
            mechanism: "Client-side script writes untrusted data into the DOM via unsafe sinks (innerHTML, location-derived HTML).",
            detect_checks: &[
                "Frontend fixtures use innerHTML/document.write with URL/hash data",
                "No Trusted Types or sink wrappers around DOM writes",
                "Client routers inject location fragments into HTML without encoding",
            ],
            remediation: "Prefer textContent/safe DOM APIs; enable Trusted Types; encode before DOM write.",
        },
    ]
}

pub fn by_id(id: &str) -> Option<VulnMechanism> {
    injection_and_xss_catalog()
        .into_iter()
        .find(|m| m.id == id)
}

pub fn ids_for_owasp(owasp_prefix: &str) -> Vec<&'static str> {
    injection_and_xss_catalog()
        .into_iter()
        .filter(|m| m.owasp.starts_with(owasp_prefix))
        .map(|m| m.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_vuln_mechanism_schema::cwe_id_well_formed;

    #[test]
    fn seven_entries_all_complete() {
        let cat = injection_and_xss_catalog();
        assert_eq!(cat.len(), 7);
        assert!(cat.iter().all(mechanism_complete));
        assert!(cat.iter().all(|m| cwe_id_well_formed(m.cwe_id)));
    }

    #[test]
    fn injection_classes_present() {
        for id in ["inj-sql", "inj-command", "inj-ldap", "inj-template"] {
            assert!(by_id(id).is_some(), "missing {id}");
        }
    }

    #[test]
    fn xss_types_present() {
        for id in ["xss-reflected", "xss-stored", "xss-dom"] {
            let m = by_id(id).unwrap();
            assert_eq!(m.cwe_id, "CWE-79");
        }
    }

    #[test]
    fn a03_filter() {
        let ids = ids_for_owasp("A03");
        assert_eq!(ids.len(), 7);
    }
}
