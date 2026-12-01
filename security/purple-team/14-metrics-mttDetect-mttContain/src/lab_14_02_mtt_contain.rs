//! Lab 14-02 — Mean time to contain (MTTC)
//!
//! **WHY:** Containment latency from detection clock — SOC improvement signal.
//! **WORKED EXAMPLE:** Average (contain_ts - detect_ts).
//! **HARD MODE:** Wipe; rebuild MTTC calculator.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct ContainSample {
    pub detect_ts: u64,
    pub contain_ts: u64,
}

pub fn mttc_seconds(samples: &[ContainSample]) -> Option<u64> {
    if samples.is_empty() {
        return None;
    }
    let mut sum = 0u64;
    for s in samples {
        if s.contain_ts < s.detect_ts {
            return None;
        }
        sum += s.contain_ts - s.detect_ts;
    }
    Some(sum / samples.len() as u64)
}

pub fn mttd_plus_mttc(mttd: u64, mttc: u64) -> u64 {
    mttd.saturating_add(mttc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_and_sum() {
        let samples = [
            ContainSample { detect_ts: 160, contain_ts: 220 },
            ContainSample { detect_ts: 280, contain_ts: 400 },
        ];
        // (60 + 120) / 2 = 90
        assert_eq!(mttc_seconds(&samples), Some(90));
        assert_eq!(mttd_plus_mttc(70, 90), 160);
    }
}
