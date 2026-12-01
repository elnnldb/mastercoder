//! Lab 14-01 — Mean time to detect (MTTD)
//!
//! **WHY:** Purple exercises measure detection latency on synthetic timelines.
//! **WORKED EXAMPLE:** Average (detect_ts - start_ts) across incidents.
//! **HARD MODE:** Wipe; rebuild MTTD calculator.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct DetectSample {
    pub start_ts: u64,  // unix seconds (synthetic)
    pub detect_ts: u64,
}

pub fn mttd_seconds(samples: &[DetectSample]) -> Option<u64> {
    if samples.is_empty() {
        return None;
    }
    let mut sum = 0u64;
    for s in samples {
        if s.detect_ts < s.start_ts {
            return None;
        }
        sum += s.detect_ts - s.start_ts;
    }
    Some(sum / samples.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        let samples = [
            DetectSample { start_ts: 100, detect_ts: 160 },
            DetectSample { start_ts: 200, detect_ts: 280 },
        ];
        // (60 + 80) / 2 = 70
        assert_eq!(mttd_seconds(&samples), Some(70));
    }

    #[test]
    fn empty_and_bad() {
        assert_eq!(mttd_seconds(&[]), None);
        assert_eq!(
            mttd_seconds(&[DetectSample { start_ts: 50, detect_ts: 40 }]),
            None
        );
    }
}
