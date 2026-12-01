//! Lab 18-01 — Kerberos-like ticket gate
//!
//! **WHY:** Apps must check realm, service, and lifetime — not only presence.
//! **WORKED EXAMPLE:** realm mismatch or expired → deny.
//! **HARD MODE:** Wipe; add renewable flag window.

#[derive(Debug, Clone)]
pub struct Ticket {
    pub realm: String,
    pub service: String,
    pub exp_unix: u64,
}

pub fn accept(t: &Ticket, expect_realm: &str, expect_service: &str, now: u64) -> bool {
    t.realm == expect_realm && t.service == expect_service && t.exp_unix > now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_ticket() {
        let t = Ticket { realm: "EX.COM".into(), service: "http/app".into(), exp_unix: 200 };
        assert!(accept(&t, "EX.COM", "http/app", 100));
    }

    #[test]
    fn deny_realm() {
        let t = Ticket { realm: "OTHER".into(), service: "http/app".into(), exp_unix: 200 };
        assert!(!accept(&t, "EX.COM", "http/app", 100));
    }

    #[test]
    fn deny_expired() {
        let t = Ticket { realm: "EX.COM".into(), service: "http/app".into(), exp_unix: 50 };
        assert!(!accept(&t, "EX.COM", "http/app", 100));
    }
}
