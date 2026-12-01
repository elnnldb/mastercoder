//! Lab 06-02 — Statistical mark fields
//!
//! **WHY:** Some marks are statistical fields (bias / parity counts), not bit strings.
//! **WORKED EXAMPLE:** Score even-parity ratio vs expected band → Present/Unknown.
//! **HARD MODE:** Wipe; rebuild statistical_mark_score + classify.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: teaching stats fields only — detection, not removal/attack.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatMark {
    Present,
    Absent,
    Unknown,
}

pub fn even_bit_ratio(bits: &[bool]) -> f64 {
    if bits.is_empty() {
        return 0.0;
    }
    let even = bits.iter().filter(|&&b| !b).count();
    even as f64 / bits.len() as f64
}

pub fn classify_stat_mark(ratio: f64, low: f64, high: f64) -> StatMark {
    if !(0.0..=1.0).contains(&ratio) {
        return StatMark::Unknown;
    }
    if ratio >= low && ratio <= high {
        StatMark::Present
    } else {
        StatMark::Absent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_detect() {
        let bits = vec![false, false, true, false]; // 0.75 even
        let r = even_bit_ratio(&bits);
        assert_eq!(classify_stat_mark(r, 0.7, 0.8), StatMark::Present);
        assert_eq!(classify_stat_mark(0.1, 0.7, 0.8), StatMark::Absent);
    }

    #[test]
    fn invalid_unknown() {
        assert_eq!(classify_stat_mark(1.5, 0.0, 1.0), StatMark::Unknown);
    }
}
