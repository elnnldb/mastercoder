//! Lab 10-02 — material break thresholding
//!
//! **WHY:** Ops triage cares about breaks above a materiality threshold.
//! Absolute and relative (bps of volume) gates classify noise vs action.
//! **WORKED EXAMPLE:** |diff|=5, threshold=5 → material; relative 50/10000=50bps
//! vs max 25bps → material.
//! **HARD MODE:** Wipe; rebuild `classify_break`.
//! NO PAN.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialErr {
    NegativeThreshold,
    NegativeVolume,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreakClass {
    Immaterial { abs_diff: i64 },
    MaterialAbs { abs_diff: i64, threshold: i64 },
    MaterialBps { abs_diff: i64, bps: i64, max_bps: i64 },
}

/// Legacy façade.
pub fn material(diff: i64, threshold: i64) -> bool {
    threshold >= 0 && diff.abs() >= threshold
}

pub fn abs_diff(internal: i64, external: i64) -> i64 {
    (internal - external).abs()
}

pub fn bps_of_volume(abs_diff: i64, volume: i64) -> Result<i64, MaterialErr> {
    if volume < 0 {
        return Err(MaterialErr::NegativeVolume);
    }
    if volume == 0 {
        return Ok(if abs_diff == 0 { 0 } else { i64::MAX / 4 });
    }
    Ok(abs_diff.saturating_mul(10_000) / volume)
}

pub fn classify_break(
    diff: i64,
    abs_threshold: i64,
    volume: i64,
    max_bps: i64,
) -> Result<BreakClass, MaterialErr> {
    if abs_threshold < 0 || max_bps < 0 {
        return Err(MaterialErr::NegativeThreshold);
    }
    let a = diff.abs();
    if a >= abs_threshold && abs_threshold > 0 {
        return Ok(BreakClass::MaterialAbs {
            abs_diff: a,
            threshold: abs_threshold,
        });
    }
    let bps = bps_of_volume(a, volume)?;
    if bps >= max_bps && max_bps > 0 {
        return Ok(BreakClass::MaterialBps {
            abs_diff: a,
            bps,
            max_bps,
        });
    }
    Ok(BreakClass::Immaterial { abs_diff: a })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_material_flag() {
        assert!(material(5, 5));
        assert!(!material(1, 5));
        assert!(!material(5, -1));
        assert_eq!(abs_diff(10, 7), 3);
    }

    #[test]
    fn absolute_material() {
        assert_eq!(
            classify_break(5, 5, 1000, 100).unwrap(),
            BreakClass::MaterialAbs {
                abs_diff: 5,
                threshold: 5
            }
        );
    }

    #[test]
    fn bps_material_and_immaterial() {
        // diff 50 on volume 10000 = 50 bps; max 25 → material bps
        assert_eq!(
            classify_break(50, 1000, 10_000, 25).unwrap(),
            BreakClass::MaterialBps {
                abs_diff: 50,
                bps: 50,
                max_bps: 25
            }
        );
        assert_eq!(
            classify_break(2, 100, 10_000, 100).unwrap(),
            BreakClass::Immaterial { abs_diff: 2 }
        );
        assert_eq!(
            classify_break(1, -1, 10, 10),
            Err(MaterialErr::NegativeThreshold)
        );
    }
}
