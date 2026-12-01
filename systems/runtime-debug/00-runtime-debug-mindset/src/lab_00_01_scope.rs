//! Lab 00-01 — Authorized runtime-debug scope
//! Failure modes: unauthorized-pid · empty-ticket · stealth-tool

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool { GdbLldb, Valgrind, AsanReport, CoreDump, StealthInjector }

pub fn allow(tool: Tool, ticket: &str, owns_process: bool) -> Result<(), &'static str> {
    if ticket.trim().is_empty() { return Err("empty-ticket"); }
    if matches!(tool, Tool::StealthInjector) { return Err("stealth-tool"); }
    if !owns_process { return Err("unauthorized-pid"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gates() {
        assert!(allow(Tool::Valgrind, "INC-1", true).is_ok());
        assert_eq!(allow(Tool::GdbLldb, "INC-1", false), Err("unauthorized-pid"));
        assert_eq!(allow(Tool::StealthInjector, "INC-1", true), Err("stealth-tool"));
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

