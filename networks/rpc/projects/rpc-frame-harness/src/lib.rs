//! Adversarial RPC frame + correlation harness.

pub fn reject_oversize(len: u32, max: u32) -> bool {
    len > max
}

pub fn orphan_response(pending_has_id: bool) -> bool {
    !pending_has_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversize() {
        assert!(reject_oversize(9_000_000, 4_000_000));
        assert!(!reject_oversize(100, 4_000_000));
    }

    #[test]
    fn orphan() {
        assert!(orphan_response(false));
        assert!(!orphan_response(true));
    }
}
