//! Lab 13-01 — RPC delivery gate
//!
//! **WHY:** Shipping without deadlines/auth/caps recreates classic outages.
//! **WORKED EXAMPLE:** Conjunction of production readiness flags.
//! **HARD MODE:** Wipe; rebuild gate + score helper.
//! Host façade — release checklist, not a cloud console.

#[derive(Debug, Clone, Copy, Default)]
pub struct RpcShipFlags {
    pub deadlines: bool,
    pub auth: bool,
    pub max_msg: bool,
    pub retry_policy: bool,
    pub breaker: bool,
}

pub fn gate(f: RpcShipFlags) -> bool {
    f.deadlines && f.auth && f.max_msg && f.retry_policy && f.breaker
}

/// Count how many gates are already green (0..=5).
pub fn ready_count(f: RpcShipFlags) -> u8 {
    [f.deadlines, f.auth, f.max_msg, f.retry_policy, f.breaker]
        .into_iter()
        .filter(|b| *b)
        .count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_required() {
        let ok = RpcShipFlags {
            deadlines: true,
            auth: true,
            max_msg: true,
            retry_policy: true,
            breaker: true,
        };
        assert!(gate(ok));
        assert_eq!(ready_count(ok), 5);
    }

    #[test]
    fn missing_any_fails() {
        let mut f = RpcShipFlags {
            deadlines: true,
            auth: true,
            max_msg: true,
            retry_policy: true,
            breaker: false,
        };
        assert!(!gate(f));
        assert_eq!(ready_count(f), 4);
        f.breaker = true;
        f.deadlines = false;
        assert!(!gate(f));
    }
}
