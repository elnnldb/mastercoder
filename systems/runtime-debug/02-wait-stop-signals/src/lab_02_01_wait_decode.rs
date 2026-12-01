//! Lab 02-01 — wait status decode (WIFSTOPPED / exit / signal)
//! Failure modes: unknown-status · empty

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitKind { Exited(u8), Signaled(u8), Stopped(u8) }

/// Host decode of synthetic wait status bit layout (not libc macros portability).
pub fn decode(status: u32) -> Result<WaitKind, &'static str> {
    // toy layout: low 8 = code, next 8 = kind: 1=exit 2=signal 3=stop
    let code = (status & 0xff) as u8;
    match (status >> 8) & 0xff {
        1 => Ok(WaitKind::Exited(code)),
        2 => Ok(WaitKind::Signaled(code)),
        3 => Ok(WaitKind::Stopped(code)),
        0 => Err("empty"),
        _ => Err("unknown-status"),
    }
}

pub fn encode(kind: WaitKind) -> u32 {
    match kind {
        WaitKind::Exited(c) => (1 << 8) | c as u32,
        WaitKind::Signaled(c) => (2 << 8) | c as u32,
        WaitKind::Stopped(c) => (3 << 8) | c as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let s = encode(WaitKind::Stopped(19)); // SIGSTOP
        assert_eq!(decode(s).unwrap(), WaitKind::Stopped(19));
        assert_eq!(decode(0), Err("empty"));
        assert_eq!(decode(0x900), Err("unknown-status"));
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

