//! Lab 16-03 — Access, parse, and misconfig mechanisms
//!
//! **WHY:** Core catalog must cover CSRF, XXE, path traversal, open redirect, IDOR/BOLA,
//! mass assignment, insecure deserialization (class), SSRF, and security-header misconfig.
//! **WORKED EXAMPLE:** structured rows + merge with injection/XSS family into full core catalog.
//! **HARD MODE:** Wipe; rebuild access/parse/misconfig catalog + merge.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use crate::lab_16_01_vuln_mechanism_schema::{mechanism_complete, VulnMechanism};
use crate::lab_16_02_injection_xss_family::injection_and_xss_catalog;

pub fn access_parse_misconfig_catalog() -> Vec<VulnMechanism> {
    vec![
        VulnMechanism {
            id: "csrf",
            name: "Cross-Site Request Forgery",
            cwe_id: "CWE-352",
            owasp: "A01:Broken Access Control",
            mechanism: "State-changing requests rely only on ambient session cookies without anti-CSRF tokens or SameSite discipline.",
            detect_checks: &[
                "Cookie session without SameSite=Lax/Strict on state-changing flows",
                "No CSRF token / double-submit / Origin check on POST/PUT/DELETE fixtures",
                "CORS allows credentialed cross-origin writes without CSRF control",
            ],
            remediation: "Anti-CSRF tokens or Fetch metadata checks; SameSite cookies; prefer non-cookie auth for APIs.",
        },
        VulnMechanism {
            id: "xxe",
            name: "XML External Entity (XXE)",
            cwe_id: "CWE-611",
            owasp: "A05:Security Misconfiguration",
            mechanism: "XML parsers resolve external entities or DTDs from untrusted documents.",
            detect_checks: &[
                "XML parser config allows external entities / DTD resolution",
                "Upload or API accepts XML without hardened parser flags",
                "Fixtures lack 'disallow DOCTYPE' / secure-processing settings",
            ],
            remediation: "Disable DTDs and external entities; prefer non-XML formats; use hardened parser defaults.",
        },
        VulnMechanism {
            id: "path-traversal",
            name: "Path Traversal",
            cwe_id: "CWE-22",
            owasp: "A01:Broken Access Control",
            mechanism: "User-controlled path segments escape the intended base directory (`../` or absolute paths).",
            detect_checks: &[
                "File APIs join user input to base path without canonicalization check",
                "Download/upload fixtures accept `..` or absolute paths",
                "No allowlist of permitted filenames/extensions",
            ],
            remediation: "Resolve + verify path stays under base dir; allowlist names; never trust client paths.",
        },
        VulnMechanism {
            id: "open-redirect",
            name: "Open Redirect",
            cwe_id: "CWE-601",
            owasp: "A01:Broken Access Control",
            mechanism: "Redirect targets are taken from untrusted parameters without an allowlist of destinations.",
            detect_checks: &[
                "Login/logout fixtures redirect using raw `next`/`returnUrl` query params",
                "No host allowlist for redirect destinations",
                "Relative-URL normalization not enforced before Location header",
            ],
            remediation: "Allowlist redirect targets; prefer relative paths under your origin; never bounce to arbitrary URLs.",
        },
        VulnMechanism {
            id: "idor-bola",
            name: "IDOR / BOLA",
            cwe_id: "CWE-639",
            owasp: "A01:Broken Access Control",
            mechanism: "Object identifiers in requests are trusted without verifying the caller owns or may access that object.",
            detect_checks: &[
                "APIs take resource IDs from path/query without ownership check in policy data",
                "Role matrix allows cross-tenant ID access (see module 07)",
                "Fixtures show same endpoint succeeding for foreign object IDs",
            ],
            remediation: "Server-side ownership/authz on every object access; prefer opaque IDs + deny-by-default.",
        },
        VulnMechanism {
            id: "mass-assignment",
            name: "Mass Assignment",
            cwe_id: "CWE-915",
            owasp: "A01:Broken Access Control",
            mechanism: "Frameworks bind request bodies onto models including privileged fields (role, is_admin, balance).",
            detect_checks: &[
                "DTO/schema accepts privileged fields from clients",
                "No explicit allowlist of writable fields per role",
                "Update fixtures change role/price via unexpected JSON keys",
            ],
            remediation: "Explicit DTO allowlists; separate admin-only fields; never auto-bind full domain models.",
        },
        VulnMechanism {
            id: "insecure-deser",
            name: "Insecure Deserialization (class)",
            cwe_id: "CWE-502",
            owasp: "A08:Software and Data Integrity Failures",
            mechanism: "Untrusted serialized blobs are deserialized into executable or privilege-bearing object graphs.",
            detect_checks: &[
                "App deserializes cookies/tokens/cache blobs with native object serializers",
                "No type allowlist / integrity MAC on serialized payloads",
                "Fixtures accept opaque binary/pickle/Java serialization from clients",
            ],
            remediation: "Prefer JSON with schema validation; sign/MAC blobs; never deserialize untrusted native formats.",
        },
        VulnMechanism {
            id: "ssrf",
            name: "Server-Side Request Forgery",
            cwe_id: "CWE-918",
            owasp: "A10:SSRF",
            mechanism: "Server fetches attacker-influenced URLs, reaching internal or metadata endpoints.",
            detect_checks: &[
                "Outbound HTTP clients take full URL from user input",
                "No allowlist of schemes/hosts; link-local/metadata ranges not blocked",
                "Webhook/import fixtures accept arbitrary destinations",
            ],
            remediation: "Allowlist destinations; block link-local and cloud metadata ranges; fetch by ID not URL when possible.",
        },
        VulnMechanism {
            id: "sec-headers-misconfig",
            name: "Security Misconfiguration — HTTP headers",
            cwe_id: "CWE-693",
            owasp: "A05:Security Misconfiguration",
            mechanism: "Responses omit protective headers (CSP, HSTS, X-Content-Type-Options, frame guards) or ship insecure defaults.",
            detect_checks: &[
                "Fixture responses missing CSP / HSTS / X-Content-Type-Options (module 06)",
                "Verbose Server/X-Powered-By headers expose stack versions",
                "Default frameworks leave debug mode or directory listing on",
            ],
            remediation: "Baseline security headers; harden defaults; remove verbose error/version banners.",
        },
    ]
}

/// Full core catalog = injection/XSS family + access/parse/misconfig family.
pub fn core_catalog() -> Vec<VulnMechanism> {
    let mut all = injection_and_xss_catalog();
    all.extend(access_parse_misconfig_catalog());
    all
}

pub fn by_id(id: &str) -> Option<VulnMechanism> {
    core_catalog().into_iter().find(|m| m.id == id)
}

pub fn catalog_ids() -> Vec<&'static str> {
    core_catalog().into_iter().map(|m| m.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_vuln_mechanism_schema::cwe_id_well_formed;

    #[test]
    fn access_family_nine_complete() {
        let cat = access_parse_misconfig_catalog();
        assert_eq!(cat.len(), 9);
        assert!(cat.iter().all(mechanism_complete));
        assert!(cat.iter().all(|m| cwe_id_well_formed(m.cwe_id)));
    }

    #[test]
    fn core_catalog_covers_required_ids() {
        let ids = catalog_ids();
        for required in [
            "inj-sql",
            "inj-command",
            "inj-ldap",
            "inj-template",
            "xss-reflected",
            "xss-stored",
            "xss-dom",
            "csrf",
            "xxe",
            "path-traversal",
            "open-redirect",
            "idor-bola",
            "mass-assignment",
            "insecure-deser",
            "ssrf",
            "sec-headers-misconfig",
        ] {
            assert!(ids.contains(&required), "missing {required}");
        }
        assert_eq!(ids.len(), 16);
    }

    #[test]
    fn idor_and_ssrf_lookup() {
        assert_eq!(by_id("idor-bola").unwrap().cwe_id, "CWE-639");
        assert_eq!(by_id("ssrf").unwrap().owasp, "A10:SSRF");
    }
}
