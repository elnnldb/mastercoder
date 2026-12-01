//! Lab 18-02 — CER fragmented OCTET STRING sketch
//!
//! **WHY:** CER may split large OCTET STRING into constructed fragments; DER keeps one primitive.
//! **WORKED EXAMPLE:** 5-byte payload with max fragment 2 → three chunks under constructed tag.
//! **HARD MODE:** Rebuild chunker; DER path always returns a single fragment.

/// Teaching constant (not the full X.690 CER fragment size table).
pub const CER_TEACHING_MAX_FRAGMENT: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FragmentPlan {
    /// If true, encode as constructed OCTET STRING (CER-style fragmentation).
    pub constructed: bool,
    pub fragments: Vec<Vec<u8>>,
}

/// Plan OCTET STRING encoding under a simplified CER/DER policy.
///
/// - `der_mode`: always one primitive fragment (even if large).
/// - otherwise: split into chunks of `max_fragment` (CER sketch).
pub fn plan_octet_string(data: &[u8], der_mode: bool, max_fragment: usize) -> FragmentPlan {
    if der_mode || data.len() <= max_fragment {
        return FragmentPlan {
            constructed: false,
            fragments: vec![data.to_vec()],
        };
    }
    let mut fragments = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let end = (i + max_fragment).min(data.len());
        fragments.push(data[i..end].to_vec());
        i = end;
    }
    FragmentPlan {
        constructed: true,
        fragments,
    }
}

/// Reassemble fragments for decode sketch.
pub fn join_fragments(plan: &FragmentPlan) -> Vec<u8> {
    plan.fragments.iter().flatten().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_always_primitive() {
        let data: Vec<u8> = (0..50).collect();
        let plan = plan_octet_string(&data, true, 10);
        assert!(!plan.constructed);
        assert_eq!(plan.fragments.len(), 1);
        assert_eq!(join_fragments(&plan), data);
    }

    #[test]
    fn cer_fragments_when_large() {
        let data = b"HELLO"; // 5 bytes
        let plan = plan_octet_string(data, false, 2);
        assert!(plan.constructed);
        assert_eq!(plan.fragments.len(), 3);
        assert_eq!(plan.fragments[0], b"HE");
        assert_eq!(plan.fragments[1], b"LL");
        assert_eq!(plan.fragments[2], b"O");
        assert_eq!(join_fragments(&plan), data);
    }

    #[test]
    fn small_stays_primitive_even_in_cer_sketch() {
        let plan = plan_octet_string(b"AB", false, 10);
        assert!(!plan.constructed);
        assert_eq!(plan.fragments.len(), 1);
    }
}
