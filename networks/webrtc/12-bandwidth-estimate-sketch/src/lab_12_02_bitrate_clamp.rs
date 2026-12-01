//! Lab 12-02 — Bitrate clamp for BWE sketches
//! Failure modes: min-gt-max · zero-min · nan-doc

pub fn clamp_bitrate(v: u32, min: u32, max: u32) -> Result<u32, &'static str> {
    if min == 0 { return Err("zero-min"); }
    if min > max { return Err("min-gt-max"); }
    Ok(v.clamp(min, max))
}

pub fn step_toward(current: u32, target: u32, max_step: u32, min: u32, max: u32) -> Result<u32, &'static str> {
    if max_step == 0 { return Err("zero-step"); }
    let desired = clamp_bitrate(target, min, max)?;
    let cur = clamp_bitrate(current, min, max)?;
    if desired > cur {
        Ok(cur.saturating_add(max_step).min(desired))
    } else {
        Ok(cur.saturating_sub(max_step).max(desired))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamps_and_steps() {
        assert_eq!(clamp_bitrate(50, 100, 1000).unwrap(), 100);
        assert_eq!(clamp_bitrate(5000, 100, 1000).unwrap(), 1000);
        assert_eq!(step_toward(100, 500, 50, 100, 1000).unwrap(), 150);
        assert_eq!(clamp_bitrate(1, 10, 5), Err("min-gt-max"));
    }
}
