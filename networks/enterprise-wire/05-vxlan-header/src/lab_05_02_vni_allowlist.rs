//! Lab 05-02 — VXLAN VNI allowlist gate
//!
//! **WHY:** Cross-tenant VNI bleed is a segmentation incident class.
//! **WORKED EXAMPLE:** Deny if VNI ∉ tenant allowlist; require I-flag.
//! **HARD MODE:** Wipe; rebuild `admit_vxlan_packet`.
//! DEFENSIVE / host façade only.

use std::collections::HashSet;

pub fn vni_allowed(vni: u32, allow: &[u32]) -> bool {
    allow.iter().any(|a| *a == vni)
}

pub fn admit_vxlan_packet(vni: u32, i_flag: bool, allow: &[u32]) -> Result<(), &'static str> {
    if !i_flag {
        return Err("missing-i-flag");
    }
    if vni > 0x00FF_FFFF {
        return Err("bad-vni");
    }
    if !vni_allowed(vni, allow) {
        return Err("deny-vni");
    }
    Ok(())
}

pub fn allow_set(allow: &[u32]) -> HashSet<u32> {
    allow.iter().copied().collect()
}

pub fn admit_set(vni: u32, i_flag: bool, allow: &HashSet<u32>) -> Result<(), &'static str> {
    if !i_flag {
        return Err("missing-i-flag");
    }
    if !allow.contains(&vni) {
        return Err("deny-vni");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admit_ok() {
        assert!(admit_vxlan_packet(100, true, &[100, 200]).is_ok());
        let s = allow_set(&[100, 200]);
        assert!(admit_set(200, true, &s).is_ok());
    }

    #[test]
    fn deny_vni_and_flag() {
        assert_eq!(admit_vxlan_packet(42, true, &[100]), Err("deny-vni"));
        assert_eq!(admit_vxlan_packet(1, false, &[1]), Err("missing-i-flag"));
        assert_eq!(
            admit_vxlan_packet(0x01FF_FFFF, true, &[0x01FF_FFFF]),
            Err("bad-vni")
        );
    }
}
