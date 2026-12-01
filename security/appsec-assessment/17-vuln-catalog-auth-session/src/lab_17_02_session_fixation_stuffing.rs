//! Lab 17-02 — Session fixation/hijack *checks* + credential-stuffing *awareness*
//!
//! **WHY:** Assess session lifecycle and stuffing *defenses* — never fixation/stuffing how-tos.
//! **WORKED EXAMPLE:** session hygiene detect checklist + rate-limit/detection presence gate.
//! **HARD MODE:** Wipe; rebuild session checks + stuffing awareness gate.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use crate::lab_17_01_authn_mfa_password::{mechanism_complete, VulnMechanism};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCheckItem {
    pub id: &'static str,
    pub concern: &'static str,
    pub look_for: &'static str,
    pub remediation: &'static str,
}

/// Presence of anti-stuffing *defenses* in YOUR auth policy (not how to stuff).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StuffingAwarenessFixture {
    pub rate_limit_present: bool,
    pub lockout_or_backoff_present: bool,
    pub anomaly_alert_present: bool,
    pub credential_breach_check_present: bool,
}

pub fn session_check_catalog() -> Vec<SessionCheckItem> {
    vec![
        SessionCheckItem {
            id: "sess-fixation",
            concern: "Session fixation",
            look_for: "Session ID unchanged across successful login in fixtures (pre-auth id reused)",
            remediation: "Rotate session identifier on authentication; invalidate pre-login session.",
        },
        SessionCheckItem {
            id: "sess-hijack-transport",
            concern: "Session hijack via transport",
            look_for: "Session cookie missing Secure and/or HttpOnly on HTTPS fixtures (module 09)",
            remediation: "Set Secure + HttpOnly (+ SameSite); force HTTPS/HSTS.",
        },
        SessionCheckItem {
            id: "sess-timeout",
            concern: "Idle / absolute timeout missing",
            look_for: "No idle or absolute session expiry documented in policy fixtures",
            remediation: "Enforce idle and absolute timeouts; re-auth for step-up actions.",
        },
        SessionCheckItem {
            id: "sess-logout",
            concern: "Logout does not invalidate server session",
            look_for: "Logout fixture leaves server-side session record valid",
            remediation: "Server-side invalidate on logout; clear cookies; revoke refresh tokens.",
        },
        SessionCheckItem {
            id: "sess-binding",
            concern: "Weak session binding",
            look_for: "Tokens reusable from arbitrary UA/IP with no binding or anomaly signal",
            remediation: "Bind sessions sensibly; detect impossible travel; revoke on risk signals.",
        },
    ]
}

pub fn stuffing_awareness_entry() -> VulnMechanism {
    VulnMechanism {
        id: "cred-stuffing-awareness",
        name: "Credential stuffing — defense awareness",
        cwe_id: "CWE-307",
        owasp: "A07:Identification and Authentication Failures",
        mechanism: "Reuse of breached username/password pairs succeeds when login lacks rate limits, lockout, MFA, and breach detection.",
        detect_checks: &[
            "Login rate limit present in auth policy fixtures",
            "Account/IP lockout or progressive backoff present",
            "Anomaly/alert hooks for sudden multi-account failures",
            "Breached-password or credential-intelligence check present",
        ],
        remediation: "Rate-limit + MFA + breached-password checks; monitor stuffing-like patterns; never document stuffing procedures.",
    }
}

/// True when fixture shows enough defensive signals against stuffing attempts.
pub fn stuffing_defenses_adequate(f: &StuffingAwarenessFixture) -> bool {
    f.rate_limit_present
        && f.lockout_or_backoff_present
        && (f.anomaly_alert_present || f.credential_breach_check_present)
}

pub fn session_gaps(items_failing: &[&str]) -> Vec<SessionCheckItem> {
    session_check_catalog()
        .into_iter()
        .filter(|c| items_failing.contains(&c.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_checks_cover_fixation_and_hijack() {
        let cat = session_check_catalog();
        assert_eq!(cat.len(), 5);
        assert!(cat.iter().any(|c| c.id == "sess-fixation"));
        assert!(cat.iter().any(|c| c.id == "sess-hijack-transport"));
    }

    #[test]
    fn stuffing_entry_is_defense_oriented() {
        let m = stuffing_awareness_entry();
        assert!(mechanism_complete(&m));
        assert!(m.remediation.contains("never document stuffing"));
        assert!(m.detect_checks.iter().any(|c| c.contains("rate limit")));
    }

    #[test]
    fn stuffing_gate() {
        let weak = StuffingAwarenessFixture {
            rate_limit_present: false,
            lockout_or_backoff_present: true,
            anomaly_alert_present: false,
            credential_breach_check_present: false,
        };
        assert!(!stuffing_defenses_adequate(&weak));

        let ok = StuffingAwarenessFixture {
            rate_limit_present: true,
            lockout_or_backoff_present: true,
            anomaly_alert_present: true,
            credential_breach_check_present: false,
        };
        assert!(stuffing_defenses_adequate(&ok));
    }

    #[test]
    fn session_gap_filter() {
        let gaps = session_gaps(&["sess-fixation", "sess-logout"]);
        assert_eq!(gaps.len(), 2);
    }
}
