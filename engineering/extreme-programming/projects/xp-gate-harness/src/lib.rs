//! Adversarial XP readiness + TDD state harness.

pub fn reject_empty_peer(id: &str) -> bool {
    id.trim().is_empty()
}

pub fn reject_oversize_frame(len: u32, max: u32) -> bool {
    len > max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_peer() {
        assert!(reject_empty_peer(""));
        assert!(!reject_empty_peer("peer-1"));
    }

    #[test]
    fn oversize() {
        assert!(reject_oversize_frame(9_000, 1024));
        assert!(!reject_oversize_frame(10, 1024));
    }
}
