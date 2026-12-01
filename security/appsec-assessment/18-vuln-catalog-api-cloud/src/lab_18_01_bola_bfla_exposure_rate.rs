//! Lab 18-01 — BOLA / BFLA, excessive data exposure, rate limiting
//!
//! **WHY:** API assessments catalog object/function authz gaps and exposure — not live bypasses.
//! **WORKED EXAMPLE:** mechanism rows + policy fixture flags for rate-limit presence.
//! **HARD MODE:** Wipe; rebuild API authz/exposure/rate catalog.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiPolicyFixture {
    pub object_level_authz_declared: bool,
    pub function_level_authz_declared: bool,
    pub response_field_allowlist: bool,
    pub rate_limit_present: bool,
}

pub fn api_access_catalog() -> Vec<VulnMechanism> {
    vec![
        VulnMechanism {
            id: "api-bola",
            name: "Broken Object Level Authorization (BOLA)",
            cwe_id: "CWE-639",
            owasp: "API1:Broken Object Level Authorization",
            mechanism: "APIs accept object IDs and return/mutate resources without verifying caller ownership or tenant scope.",
            detect_checks: &[
                "Path/query IDs used without ownership check in policy matrix",
                "Cross-tenant ID access succeeds in authorized fixture review",
                "No central object-authz helper referenced by handlers",
            ],
            remediation: "Enforce object-level authz on every read/write; deny-by-default; test with foreign IDs in fixtures.",
        },
        VulnMechanism {
            id: "api-bfla",
            name: "Broken Function Level Authorization (BFLA)",
            cwe_id: "CWE-285",
            owasp: "API5:Broken Function Level Authorization",
            mechanism: "Administrative or privileged functions are reachable by roles that should be denied.",
            detect_checks: &[
                "Admin routes lack role gate in OpenAPI/policy fixtures",
                "Same handler serves user and admin actions without function check",
                "Role × endpoint matrix missing privileged methods (module 07)",
            ],
            remediation: "Explicit function-level authz; separate admin APIs; deny-by-default on privileged ops.",
        },
        VulnMechanism {
            id: "api-excessive-exposure",
            name: "Excessive data exposure",
            cwe_id: "CWE-213",
            owasp: "API3:Excessive Data Exposure",
            mechanism: "APIs return full objects (PII, secrets, internal fields) and rely on clients to filter.",
            detect_checks: &[
                "Response schemas include password hashes, tokens, or internal IDs",
                "No server-side field allowlist / DTO projection",
                "List endpoints return more fields than UI needs",
            ],
            remediation: "Project responses via DTOs; never return secrets; classify sensitive fields.",
        },
        VulnMechanism {
            id: "api-no-rate-limit",
            name: "Lack of rate limiting",
            cwe_id: "CWE-770",
            owasp: "API4:Unrestricted Resource Consumption",
            mechanism: "Expensive or auth-sensitive endpoints accept unbounded request volume.",
            detect_checks: &[
                "No rate-limit middleware on auth, search, or export endpoints",
                "Policy fixtures omit per-IP / per-token quotas",
                "Bulk endpoints lack pagination ceilings",
            ],
            remediation: "Apply rate limits and quotas; back-pressure expensive ops; alert on abuse patterns.",
        },
    ]
}

pub fn api_policy_gaps(f: &ApiPolicyFixture) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if !f.object_level_authz_declared {
        gaps.push("api-bola");
    }
    if !f.function_level_authz_declared {
        gaps.push("api-bfla");
    }
    if !f.response_field_allowlist {
        gaps.push("api-excessive-exposure");
    }
    if !f.rate_limit_present {
        gaps.push("api-no-rate-limit");
    }
    gaps
}

pub fn mechanism_complete(m: &VulnMechanism) -> bool {
    !m.id.is_empty()
        && !m.name.is_empty()
        && !m.cwe_id.is_empty()
        && !m.owasp.is_empty()
        && !m.mechanism.is_empty()
        && !m.detect_checks.is_empty()
        && !m.remediation.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_four_complete() {
        let cat = api_access_catalog();
        assert_eq!(cat.len(), 4);
        assert!(cat.iter().all(mechanism_complete));
    }

    #[test]
    fn gaps_from_weak_fixture() {
        let f = ApiPolicyFixture {
            object_level_authz_declared: false,
            function_level_authz_declared: true,
            response_field_allowlist: false,
            rate_limit_present: false,
        };
        let gaps = api_policy_gaps(&f);
        assert!(gaps.contains(&"api-bola"));
        assert!(gaps.contains(&"api-excessive-exposure"));
        assert!(gaps.contains(&"api-no-rate-limit"));
        assert!(!gaps.contains(&"api-bfla"));
    }
}
