//! Adversarial wire caps harness — oversize frames and VNI deny list.

pub fn reject_oversize(len: u32, max: u32) -> bool {
    len > max
}

pub fn vni_denied(vni: u32, deny: &[u32]) -> bool {
    deny.iter().any(|d| *d == vni)
}

pub fn admit_overlay_frame(len: u32, max: u32, vni: u32, deny: &[u32]) -> bool {
  !(reject_oversize(len, max) || vni_denied(vni, deny))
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
    fn vni_deny() {
        assert!(vni_denied(42, &[1, 42, 99]));
        assert!(!vni_denied(7, &[1, 42]));
    }

    #[test]
    fn combined_fail_closed() {
        assert!(!admit_overlay_frame(5_000, 1500, 42, &[42]));
        assert!(admit_overlay_frame(500, 1500, 7, &[42]));
    }
}
