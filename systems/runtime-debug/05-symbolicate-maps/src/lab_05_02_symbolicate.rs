//! Lab 05-02 — Symbolicate address with base + symbol table
//! Failure modes: no-sym · unmapped · empty-table

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sym { pub name: String, pub start: u64, pub size: u64 }

pub fn symbolicate(syms: &[Sym], module_base: u64, addr: u64) -> Result<String, &'static str> {
    if syms.is_empty() { return Err("empty-table"); }
    if addr < module_base { return Err("unmapped"); }
    let off = addr - module_base;
    for s in syms {
        if off >= s.start && off < s.start.saturating_add(s.size) {
            return Ok(format!("{}+0x{:x}", s.name, off - s.start));
        }
    }
    Err("no-sym")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hits() {
        let syms = [Sym { name: "main".into(), start: 0x100, size: 0x50 }];
        assert_eq!(symbolicate(&syms, 0x400000, 0x400120).unwrap(), "main+0x20");
        assert_eq!(symbolicate(&syms, 0x400000, 0x400200), Err("no-sym"));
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

