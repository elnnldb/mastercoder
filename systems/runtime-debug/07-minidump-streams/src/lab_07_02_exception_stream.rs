//! Lab 07-02 — Exception stream fields
//! Failure modes: bad-code · missing-addr · empty-thread

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionRec { pub thread_id: u32, pub code: u32, pub addr: u64 }

pub fn parse_exception(thread_id: u32, code: u32, addr: u64) -> Result<ExceptionRec, &'static str> {
    if thread_id == 0 { return Err("empty-thread"); }
    if code == 0 { return Err("bad-code"); }
    if addr == 0 && code == 0xc0000005 { return Err("missing-addr"); } // access viol toy
    Ok(ExceptionRec { thread_id, code, addr })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        assert!(parse_exception(1, 0xc0000005, 0xdead).is_ok());
        assert_eq!(parse_exception(0, 1, 1), Err("empty-thread"));
        assert_eq!(parse_exception(1, 0xc0000005, 0), Err("missing-addr"));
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

