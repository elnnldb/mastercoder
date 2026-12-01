//! Adversarial runtime-triage gates.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum St { Detached, Stopped }

pub fn attach_once(cur: St) -> Result<St, &'static str> {
    match cur {
        St::Detached => Ok(St::Stopped),
        St::Stopped => Err("double-attach"),
    }
}

pub fn definite_leak_fail(definite_bytes: u64) -> Result<(), &'static str> {
    if definite_bytes > 0 { Err("definite-leak") } else { Ok(()) }
}

pub fn share_dump(text: &str, secrets: &[&str]) -> Result<(), &'static str> {
    let lower = text.to_ascii_lowercase();
    for s in secrets {
        if !s.is_empty() && lower.contains(&s.to_ascii_lowercase()) {
            return Err("secret-leak");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gates() {
        assert_eq!(attach_once(St::Stopped), Err("double-attach"));
        assert_eq!(definite_leak_fail(16), Err("definite-leak"));
        assert_eq!(share_dump("token=ABC", &["ABC"]), Err("secret-leak"));
        assert!(share_dump("ok", &["ABC"]).is_ok());
    }
}
