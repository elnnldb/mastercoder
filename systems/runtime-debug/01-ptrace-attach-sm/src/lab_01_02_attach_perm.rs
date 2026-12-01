//! Lab 01-02 — Attach permission gates (Yama/scope façade)
//! Failure modes: ptrace_scope · eperm · self-attach

pub fn may_attach(tracer_uid: u32, tracee_uid: u32, yama_scope: u8, same_pid: bool) -> Result<(), &'static str> {
    if same_pid { return Err("self-attach"); }
    match yama_scope {
        0 => Ok(()), // classic
        1 => if tracer_uid == tracee_uid { Ok(()) } else { Err("eperm") },
        2 | 3 => Err("ptrace_scope"),
        _ => Err("bad-scope"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yama() {
        assert!(may_attach(1000, 1000, 1, false).is_ok());
        assert_eq!(may_attach(1000, 0, 1, false), Err("eperm"));
        assert_eq!(may_attach(1000, 1000, 3, false), Err("ptrace_scope"));
        assert_eq!(may_attach(1, 1, 0, true), Err("self-attach"));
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

