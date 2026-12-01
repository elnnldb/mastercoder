//! Lab 13-01 — Runtime-debug delivery gate
//! Failure modes: partial-flags

#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub attach_sm: bool,
    pub unwind_symbolicate: bool,
    pub core_or_minidump: bool,
    pub valgrind_or_asan: bool,
    pub dump_redaction: bool,
}

pub fn gate(f: Flags) -> bool {
    f.attach_sm && f.unwind_symbolicate && f.core_or_minidump && f.valgrind_or_asan && f.dump_redaction
}

pub fn missing(f: Flags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.attach_sm { m.push("attach_sm"); }
    if !f.unwind_symbolicate { m.push("unwind_symbolicate"); }
    if !f.core_or_minidump { m.push("core_or_minidump"); }
    if !f.valgrind_or_asan { m.push("valgrind_or_asan"); }
    if !f.dump_redaction { m.push("dump_redaction"); }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_on() {
        let f = Flags { attach_sm: true, unwind_symbolicate: true, core_or_minidump: true, valgrind_or_asan: true, dump_redaction: true };
        assert!(gate(f));
        assert!(missing(Flags::default()).contains(&"attach_sm"));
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

