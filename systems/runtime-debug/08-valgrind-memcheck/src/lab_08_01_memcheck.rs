//! Lab 08-01 — Valgrind Memcheck error records
//! Failure modes: unknown-kind · empty-stack · bad-addr

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McKind { InvalidRead, InvalidWrite, UseUninit, InvalidFree, MismatchedFree }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McError { pub kind: McKind, pub addr: u64, pub size: u32, pub frames: Vec<String> }

pub fn parse_kind(s: &str) -> Result<McKind, &'static str> {
    match s {
        "InvalidRead" => Ok(McKind::InvalidRead),
        "InvalidWrite" => Ok(McKind::InvalidWrite),
        "UseUninit" | "UninitValue" => Ok(McKind::UseUninit),
        "InvalidFree" => Ok(McKind::InvalidFree),
        "MismatchedFree" => Ok(McKind::MismatchedFree),
        "" => Err("unknown-kind"),
        _ => Err("unknown-kind"),
    }
}

pub fn make_error(kind: &str, addr: u64, size: u32, frames: &[&str]) -> Result<McError, &'static str> {
    if addr == 0 { return Err("bad-addr"); }
    if frames.is_empty() { return Err("empty-stack"); }
    Ok(McError {
        kind: parse_kind(kind)?,
        addr,
        size,
        frames: frames.iter().map(|s| (*s).into()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records() {
        let e = make_error("InvalidRead", 0x1000, 4, &["main", "foo"]).unwrap();
        assert_eq!(e.kind, McKind::InvalidRead);
        assert_eq!(make_error("InvalidRead", 0, 4, &["main"]), Err("bad-addr"));
        assert_eq!(make_error("Nope", 1, 1, &["a"]), Err("unknown-kind"));
    }
}
