//! Lab 08-02 — DoT max frame policy
//!
//! **WHY:** Oversized length fields are dropped before TLS app data hits parser.
//! **WORKED EXAMPLE:** `admit_dot_frame(len, max)`.
//! **HARD MODE:** Wipe; rebuild policy helper.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

pub fn admit_dot_frame(length: u16, max: u16) -> Result<(), &'static str> {
    if length == 0 {
        return Err("zero");
    }
    if length > max {
        return Err("oversize");
    }
    Ok(())
}

pub fn max_frames_per_conn(seen: u32, limit: u32) -> Result<(), &'static str> {
    if seen >= limit {
        return Err("rate-limit");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap() {
        assert!(admit_dot_frame(512, 1232).is_ok());
        assert_eq!(admit_dot_frame(2000, 1232), Err("oversize"));
    }

    #[test]
    fn rate() {
        assert!(max_frames_per_conn(9, 10).is_ok());
        assert_eq!(max_frames_per_conn(10, 10), Err("rate-limit"));
    }
}
