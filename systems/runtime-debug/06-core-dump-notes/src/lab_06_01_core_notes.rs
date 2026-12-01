//! Lab 06-01 — ELF core note catalog IR
//! Failure modes: unknown-note · trunc · empty

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteKind { Prstatus, Prpsinfo, Auxv, File, Unknown }

pub fn classify_note(name: &str, typ: u32) -> Result<NoteKind, &'static str> {
    if name.is_empty() { return Err("empty"); }
    Ok(match (name, typ) {
        ("CORE", 1) => NoteKind::Prstatus,
        ("CORE", 3) => NoteKind::Prpsinfo,
        ("CORE", 6) => NoteKind::Auxv,
        ("CORE", 0x46494c45) => NoteKind::File, // FILE
        ("CORE", _) => NoteKind::Unknown,
        _ => return Err("unknown-note"),
    })
}

pub fn require_prstatus(notes: &[NoteKind]) -> Result<(), &'static str> {
    if notes.is_empty() { return Err("trunc"); }
    if notes.iter().any(|n| *n == NoteKind::Prstatus) { Ok(()) } else { Err("trunc") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes() {
        assert_eq!(classify_note("CORE", 1).unwrap(), NoteKind::Prstatus);
        assert!(require_prstatus(&[NoteKind::Prstatus, NoteKind::File]).is_ok());
        assert_eq!(require_prstatus(&[NoteKind::File]), Err("trunc"));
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

