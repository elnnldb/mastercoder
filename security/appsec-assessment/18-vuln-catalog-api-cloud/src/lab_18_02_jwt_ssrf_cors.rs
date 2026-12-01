//! Lab 18-02 — JWT misconfig checklist, metadata SSRF, CORS checklist
//!
//! **WHY:** Cloud/API reviews need detect checklists — not token forgeries or SSRF attack paths.
//! **WORKED EXAMPLE:** JWT detect items (incl. alg none *awareness*), metadata SSRF, CORS flags.
//! **HARD MODE:** Wipe; rebuild JWT/SSRF/CORS checklists + evaluators.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use crate::lab_18_01_bola_bfla_exposure_rate::{mechanism_complete, VulnMechanism};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistItem {
    pub id: &'static str,
    pub look_for: &'static str,
    pub remediation: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JwtConfigFixture {
    pub rejects_alg_none: bool,
    pub algorithm_allowlist: bool,
    pub verifies_signature: bool,
    pub validates_exp_nbf: bool,
    pub audience_issuer_checked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorsConfigFixture {
    pub allow_origin_is_wildcard_with_credentials: bool,
    pub reflects_arbitrary_origin: bool,
    pub allows_dangerous_methods_without_need: bool,
    pub allowlist_documented: bool,
}

pub fn jwt_misconfig_checklist() -> Vec<ChecklistItem> {
    vec![
        ChecklistItem {
            id: "jwt-alg-none",
            look_for: "Verifier accepts or fails to reject `alg: none` / unsigned tokens (detect-item awareness only)",
            remediation: "Deny `none`; require explicit algorithm allowlist in verifier config.",
        },
        ChecklistItem {
            id: "jwt-alg-confusion",
            look_for: "Library trusts token header `alg` without server-side allowlist (e.g. HS/RS confusion risk)",
            remediation: "Pin expected algorithm(s) in code; never trust client-supplied alg alone.",
        },
        ChecklistItem {
            id: "jwt-no-exp",
            look_for: "Tokens validated without exp/nbf checks in fixture config",
            remediation: "Require exp (and nbf when used); reject expired tokens.",
        },
        ChecklistItem {
            id: "jwt-weak-secret",
            look_for: "HMAC secret is short, default, or committed in repo fixtures",
            remediation: "Use high-entropy secrets from a secret manager; rotate.",
        },
        ChecklistItem {
            id: "jwt-aud-iss",
            look_for: "Audience/issuer claims not validated against expected values",
            remediation: "Validate aud and iss; reject unexpected tokens.",
        },
    ]
}

pub fn jwt_config_gaps(f: &JwtConfigFixture) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if !f.rejects_alg_none {
        gaps.push("jwt-alg-none");
    }
    if !f.algorithm_allowlist {
        gaps.push("jwt-alg-confusion");
    }
    if !f.validates_exp_nbf {
        gaps.push("jwt-no-exp");
    }
    if !f.verifies_signature {
        gaps.push("jwt-weak-secret");
    }
    if !f.audience_issuer_checked {
        gaps.push("jwt-aud-iss");
    }
    gaps
}

pub fn ssrf_metadata_entry() -> VulnMechanism {
    VulnMechanism {
        id: "ssrf-cloud-metadata",
        name: "SSRF toward cloud metadata",
        cwe_id: "CWE-918",
        owasp: "A10:SSRF",
        mechanism: "Server-side URL fetch can reach link-local/cloud metadata endpoints (e.g. 169.254.169.254) when destinations are not allowlisted.",
        detect_checks: &[
            "Outbound fetch accepts user-controlled hosts without allowlist",
            "No block on link-local / metadata IP ranges in egress policy",
            "IMDSv2 hop-limit / metadata auth not required on compute fixtures",
        ],
        remediation: "Allowlist egress; block metadata/link-local ranges; prefer IMDSv2; fetch by resource ID not URL.",
    }
}

pub fn cors_misconfig_checklist() -> Vec<ChecklistItem> {
    vec![
        ChecklistItem {
            id: "cors-wildcard-creds",
            look_for: "Access-Control-Allow-Origin is `*` together with Access-Control-Allow-Credentials: true",
            remediation: "Never combine wildcard origin with credentials; use explicit allowlist.",
        },
        ChecklistItem {
            id: "cors-reflect-origin",
            look_for: "Server reflects arbitrary Origin header into ACAO without allowlist",
            remediation: "Allowlist trusted origins; reject others.",
        },
        ChecklistItem {
            id: "cors-methods-excess",
            look_for: "ACAM allows TRACE/unnecessary methods broadly",
            remediation: "Permit only methods the API needs.",
        },
        ChecklistItem {
            id: "cors-no-allowlist",
            look_for: "No documented CORS allowlist in config fixtures",
            remediation: "Document and enforce origin allowlist per environment.",
        },
    ]
}

pub fn cors_config_gaps(f: &CorsConfigFixture) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if f.allow_origin_is_wildcard_with_credentials {
        gaps.push("cors-wildcard-creds");
    }
    if f.reflects_arbitrary_origin {
        gaps.push("cors-reflect-origin");
    }
    if f.allows_dangerous_methods_without_need {
        gaps.push("cors-methods-excess");
    }
    if !f.allowlist_documented {
        gaps.push("cors-no-allowlist");
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_checklist_includes_alg_none_awareness() {
        let items = jwt_misconfig_checklist();
        assert!(items.iter().any(|i| i.id == "jwt-alg-none"));
        let none = items.iter().find(|i| i.id == "jwt-alg-none").unwrap();
        assert!(none.look_for.contains("detect-item awareness"));
        assert!(!none.look_for.to_lowercase().contains("how to forge"));
        assert!(!none.remediation.to_lowercase().contains("forge"));
    }

    #[test]
    fn jwt_gaps() {
        let f = JwtConfigFixture {
            rejects_alg_none: false,
            algorithm_allowlist: true,
            verifies_signature: true,
            validates_exp_nbf: false,
            audience_issuer_checked: true,
        };
        let gaps = jwt_config_gaps(&f);
        assert_eq!(gaps, vec!["jwt-alg-none", "jwt-no-exp"]);
    }

    #[test]
    fn metadata_ssrf_complete() {
        let m = ssrf_metadata_entry();
        assert!(mechanism_complete(&m));
        assert!(m.detect_checks.iter().any(|c| c.contains("metadata")));
    }

    #[test]
    fn cors_gaps() {
        let bad = CorsConfigFixture {
            allow_origin_is_wildcard_with_credentials: true,
            reflects_arbitrary_origin: true,
            allows_dangerous_methods_without_need: false,
            allowlist_documented: false,
        };
        let gaps = cors_config_gaps(&bad);
        assert!(gaps.contains(&"cors-wildcard-creds"));
        assert!(gaps.contains(&"cors-reflect-origin"));
        assert!(gaps.contains(&"cors-no-allowlist"));
        assert!(!gaps.contains(&"cors-methods-excess"));
    }
}
