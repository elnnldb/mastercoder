//! Lab 03-01 — Register snapshot IR
//! Failure modes: missing-pc · trunc · unknown-arch

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regs {
    pub arch: String,
    pub pc: u64,
    pub sp: u64,
    pub gprs: Vec<u64>,
}

pub fn parse_regs(arch: &str, vals: &[u64]) -> Result<Regs, &'static str> {
    if arch != "aarch64" && arch != "x86_64" { return Err("unknown-arch"); }
    if vals.len() < 2 { return Err("trunc"); }
    let pc = vals[0];
    let sp = vals[1];
    if pc == 0 { return Err("missing-pc"); }
    Ok(Regs { arch: arch.into(), pc, sp, gprs: vals[2..].to_vec() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        let r = parse_regs("aarch64", &[0x1000, 0x7fff, 1, 2]).unwrap();
        assert_eq!(r.pc, 0x1000);
        assert_eq!(parse_regs("aarch64", &[0, 1]), Err("missing-pc"));
        assert_eq!(parse_regs("riscv", &[1, 2]), Err("unknown-arch"));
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

