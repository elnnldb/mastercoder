//! Lab 06-01 — Bit-pattern mark fields
//!
//! **WHY:** Watermark *detection* is field/data engineering — not stripping DRM.
//! **WORKED EXAMPLE:** Detect expected bit pattern in a byte vector field.
//! **HARD MODE:** Wipe; rebuild detect_bit_pattern.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: synthetic mark fields as data — not a circumvention toolkit.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkPresence {
    Present,
    Absent,
}

pub fn detect_bit_pattern(payload: &[u8], pattern: &[u8]) -> MarkPresence {
    if pattern.is_empty() {
        return MarkPresence::Absent;
    }
    if payload.windows(pattern.len()).any(|w| w == pattern) {
        MarkPresence::Present
    } else {
        MarkPresence::Absent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_pattern() {
        assert_eq!(
            detect_bit_pattern(&[0, 1, 2, 0xAA, 0x55, 9], &[0xAA, 0x55]),
            MarkPresence::Present
        );
    }

    #[test]
    fn absent_when_missing() {
        assert_eq!(
            detect_bit_pattern(&[1, 2, 3], &[0xAA]),
            MarkPresence::Absent
        );
    }
}
