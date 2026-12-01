//! Lab 17-01 — Authn failures, MFA bypass classes, password storage
//!
//! **WHY:** Defenders catalog *where* auth breaks — not how to crack accounts.
//! **WORKED EXAMPLE:** VulnMechanism-style rows + MFA bypass *class* checklist items.
//! **HARD MODE:** Wipe; rebuild authn/MFA/password catalog.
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

/// MFA failure modes as checklist *classes* (what to verify exists) — not bypass recipes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MfaBypassClassCheck {
    pub class_id: &'static str,
    pub description: &'static str,
    pub detect_item: &'static str,
}

pub fn authn_password_catalog() -> Vec<VulnMechanism> {
    vec![
        VulnMechanism {
            id: "authn-weak-credentials",
            name: "Authentication — weak or default credentials",
            cwe_id: "CWE-521",
            owasp: "A07:Identification and Authentication Failures",
            mechanism: "Accounts accept weak passwords or ship with default/shared credentials.",
            detect_checks: &[
                "Password policy fixture lacks length/complexity/breach-check rules",
                "Default admin credentials documented or left in config fixtures",
                "No forced password change on first login for provisioned accounts",
            ],
            remediation: "Enforce strong password policy + breached-password checks; rotate defaults; MFA for privileged roles.",
        },
        VulnMechanism {
            id: "authn-user-enum",
            name: "Authentication — user enumeration",
            cwe_id: "CWE-203",
            owasp: "A07:Identification and Authentication Failures",
            mechanism: "Login/reset responses differ by whether a username exists, leaking account validity.",
            detect_checks: &[
                "Login/reset fixtures return distinct messages or timing for unknown users",
                "Registration reveals 'email already taken' without rate limits",
                "Error codes differ between bad-user vs bad-password paths",
            ],
            remediation: "Uniform responses and timing; generic errors; rate-limit sensitive flows.",
        },
        VulnMechanism {
            id: "authn-no-lockout",
            name: "Authentication — missing lockout / throttle",
            cwe_id: "CWE-307",
            owasp: "A07:Identification and Authentication Failures",
            mechanism: "Unlimited online password guessing is possible because throttling/lockout is absent.",
            detect_checks: &[
                "Auth fixtures show no progressive delay or account lock after failures",
                "No CAPTCHA / risk signal after repeated failed logins",
                "IP/account attempt counters absent in policy data",
            ],
            remediation: "Rate-limit and lockout with safe unlock path; alert on spikes; prefer MFA.",
        },
        VulnMechanism {
            id: "password-storage-failure",
            name: "Password storage failure",
            cwe_id: "CWE-916",
            owasp: "A02:Cryptographic Failures",
            mechanism: "Passwords stored as plaintext, reversible encryption, or fast hashes (MD5/SHA1) instead of a memory-hard KDF.",
            detect_checks: &[
                "User table fixtures store plaintext or reversible 'encrypted' passwords",
                "Hash algorithm is MD5/SHA1/SHA256-without-salt (not Argon2/bcrypt/scrypt/PBKDF2)",
                "No per-password salt / work-factor documented (link crypto track conceptually)",
            ],
            remediation: "Store only salted memory-hard KDF outputs (Argon2id/bcrypt/scrypt); never reversible password encryption.",
        },
    ]
}

pub fn mfa_bypass_class_checks() -> Vec<MfaBypassClassCheck> {
    vec![
        MfaBypassClassCheck {
            class_id: "mfa-skip-on-remember",
            description: "MFA skipped via overly long 'remember device' without re-auth on sensitive actions",
            detect_item: "Sensitive actions accept remembered-device cookie without step-up MFA",
        },
        MfaBypassClassCheck {
            class_id: "mfa-backup-codes-unthrottled",
            description: "Backup/recovery codes accepted without rate limits or audit",
            detect_item: "Recovery-code endpoint lacks attempt throttling in fixtures/policy",
        },
        MfaBypassClassCheck {
            class_id: "mfa-disabled-via-api",
            description: "MFA can be disabled without proving possession of the second factor",
            detect_item: "Disable-MFA API requires only session password, not current MFA proof",
        },
        MfaBypassClassCheck {
            class_id: "mfa-not-enforced-admin",
            description: "Privileged roles can authenticate without MFA enrollment",
            detect_item: "Admin role policy allows login without enrolled MFA factor",
        },
    ]
}

pub fn by_id(id: &str) -> Option<VulnMechanism> {
    authn_password_catalog()
        .into_iter()
        .find(|m| m.id == id)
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
    fn authn_catalog_complete() {
        let cat = authn_password_catalog();
        assert_eq!(cat.len(), 4);
        assert!(cat.iter().all(mechanism_complete));
        assert!(by_id("password-storage-failure")
            .unwrap()
            .remediation
            .contains("Argon2"));
    }

    #[test]
    fn mfa_classes_are_checklist_not_exploits() {
        let checks = mfa_bypass_class_checks();
        assert_eq!(checks.len(), 4);
        for c in &checks {
            assert!(!c.detect_item.is_empty());
            assert!(
                c.detect_item.contains("fixture")
                    || c.detect_item.contains("policy")
                    || c.detect_item.contains("API")
                    || c.detect_item.contains("actions")
                    || c.detect_item.contains("endpoint")
                    || c.detect_item.contains("role"),
                "detect items should be review checks: {}",
                c.detect_item
            );
        }
    }
}
