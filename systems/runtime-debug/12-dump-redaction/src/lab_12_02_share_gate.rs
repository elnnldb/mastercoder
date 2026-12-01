//! Lab 12-02 — Dump share gate checklist
//! Failure modes: partial · unknown-label

#[derive(Debug, Clone, Copy, Default)]
pub struct DumpFlags {
    pub redacted: bool,
    pub ticketed: bool,
    pub minimized: bool,
    pub no_customer_pii: bool,
}

pub fn share_ok(f: DumpFlags) -> bool {
    f.redacted && f.ticketed && f.minimized && f.no_customer_pii
}

pub fn label_ok(l: &str) -> Result<(), &'static str> {
    match l {
        "internal" | "vendor-under-nda" => Ok(()),
        "" => Err("empty"),
        _ => Err("unknown-label"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate() {
        assert!(!share_ok(DumpFlags { redacted: true, ..DumpFlags::default() }));
        assert!(share_ok(DumpFlags { redacted: true, ticketed: true, minimized: true, no_customer_pii: true }));
        assert_eq!(label_ok("public-slack"), Err("unknown-label"));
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

