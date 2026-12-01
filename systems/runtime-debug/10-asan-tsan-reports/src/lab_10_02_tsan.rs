//! Lab 10-02 — TSan data-race pair parse
//! Failure modes: missing-pair · empty · bad-loc

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceLoc { pub file: String, pub line: u32 }

pub fn parse_loc(s: &str) -> Result<RaceLoc, &'static str> {
    // file.c:12
    let (f, l) = s.rsplit_once(':').ok_or("bad-loc")?;
    if f.is_empty() { return Err("bad-loc"); }
    let line: u32 = l.parse().map_err(|_| "bad-loc")?;
    if line == 0 { return Err("bad-loc"); }
    Ok(RaceLoc { file: f.into(), line })
}

pub fn race_pair(a: &str, b: &str) -> Result<(RaceLoc, RaceLoc), &'static str> {
    if a.is_empty() || b.is_empty() { return Err("empty"); }
    let la = parse_loc(a)?;
    let lb = parse_loc(b)?;
    if la == lb { return Err("missing-pair"); }
    Ok((la, lb))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair() {
        let (a, b) = race_pair("a.c:10", "b.c:20").unwrap();
        assert_eq!(a.line, 10);
        assert_eq!(race_pair("a.c:10", "a.c:10"), Err("missing-pair"));
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u64(v: u64, max: u64) -> Result<u64, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty(" "), Err("empty"));
        assert_eq!(clamp_u64(9, 5), Err("over-max"));
        assert_eq!(clamp_u64(3, 5).unwrap(), 3);
    }
}

