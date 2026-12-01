//! Lab 13-01 — Max QDCOUNT cap
//!
//! **WHY:** Huge section counts claim work the buffer cannot back — reject early.
//! **WORKED EXAMPLE:** Cap QDCOUNT before allocating question parsers.
//! **HARD MODE:** Wipe; rebuild count gates.
//! DEFENSIVE — teach caps; do not weaponize.

pub const MAX_QDCOUNT: u16 = 32;
pub const MAX_ANCOUNT: u16 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapResult {
    Accept,
    RejectOversize,
}

pub fn cap_qdcount(qd: u16) -> CapResult {
    if qd > MAX_QDCOUNT {
        CapResult::RejectOversize
    } else {
        CapResult::Accept
    }
}

pub fn cap_section_counts(qd: u16, an: u16, ns: u16, ar: u16) -> CapResult {
    if qd > MAX_QDCOUNT || an > MAX_ANCOUNT || ns > MAX_ANCOUNT || ar > MAX_ANCOUNT {
        CapResult::RejectOversize
    } else {
        CapResult::Accept
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal() {
        assert_eq!(cap_qdcount(1), CapResult::Accept);
        assert_eq!(cap_section_counts(1, 1, 0, 0), CapResult::Accept);
    }

    #[test]
    fn rejects_bomb_count() {
        assert_eq!(cap_qdcount(5000), CapResult::RejectOversize);
        assert_eq!(cap_section_counts(1, 10_000, 0, 0), CapResult::RejectOversize);
    }
}
