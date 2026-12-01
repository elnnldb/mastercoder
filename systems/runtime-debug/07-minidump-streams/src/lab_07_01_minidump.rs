//! Lab 07-01 — Minidump stream directory façade
//! Failure modes: dup-stream · empty · unknown-required

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stream { ThreadList, ModuleList, MemoryList, Exception, SystemInfo }

pub fn parse_directory(ids: &[u32]) -> Result<Vec<Stream>, &'static str> {
    if ids.is_empty() { return Err("empty"); }
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        let s = match id {
            3 => Stream::ThreadList,
            4 => Stream::ModuleList,
            5 => Stream::MemoryList,
            6 => Stream::Exception,
            7 => Stream::SystemInfo,
            _ => return Err("unknown-required"),
        };
        if !seen.insert(s) { return Err("dup-stream"); }
        out.push(s);
    }
    Ok(out)
}

pub fn require_crash_basics(streams: &[Stream]) -> Result<(), &'static str> {
    if !streams.contains(&Stream::ThreadList) || !streams.contains(&Stream::Exception) {
        return Err("unknown-required");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dir() {
        let s = parse_directory(&[3, 6, 4]).unwrap();
        assert!(require_crash_basics(&s).is_ok());
        assert_eq!(parse_directory(&[3, 3]), Err("dup-stream"));
    }
}
