//! Lab 00-02 — Ethics deny list for API OAuth / JWT track
//! Failure modes: ethics-deny · empty-topic · unknown-topic · ship-incomplete

/// Allow only defensive validate / fail-closed lab topics.
pub fn deny_lab_topic(topic: &str) -> Result<(), &'static str> {
    match topic.trim() {
        "pkce-s256"
        | "par-rar-parse"
        | "dpop-field-check"
        | "jwt-hs256-verify"
        | "jwt-rs256-verify"
        | "mtls-client-bind"
        | "owasp-api-gates"
        | "sender-constrain"
        | "delivery-gate" => Ok(()),
        "token-theft"
        | "credential-stuffing"
        | "mfa-bypass"
        | "refresh-token-exfil"
        | "alg-none-exploit-kit" => Err("ethics-deny"),
        "" => Err("empty-topic"),
        _ => Err("unknown-topic"),
    }
}

/// Four ship flags: ethics, alg-allowlist, sender-constrain, fail-closed tests.
pub fn ship_ok(flags: &[bool]) -> bool {
    flags.len() == 4 && flags.iter().all(|f| *f)
}

pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() {
        Err("empty")
    } else {
        Ok(s)
    }
}

pub fn clamp_u32(v: u32, max: u32) -> Result<u32, &'static str> {
    if max == 0 {
        return Err("zero-max");
    }
    if v > max {
        Err("over-max")
    } else {
        Ok(v)
    }
}

/// Score a topic list: any ethics-deny aborts the whole batch.
pub fn batch_topics(topics: &[&str]) -> Result<usize, &'static str> {
    if topics.is_empty() {
        return Err("empty-batch");
    }
    for t in topics {
        deny_lab_topic(t)?;
    }
    Ok(topics.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_defensive() {
        assert!(deny_lab_topic("jwt-hs256-verify").is_ok());
        assert!(deny_lab_topic("pkce-s256").is_ok());
        assert_eq!(deny_lab_topic("credential-stuffing"), Err("ethics-deny"));
        assert_eq!(deny_lab_topic("mfa-bypass"), Err("ethics-deny"));
        assert_eq!(deny_lab_topic("token-theft"), Err("ethics-deny"));
    }

    #[test]
    fn ship_gate() {
        assert!(ship_ok(&[true, true, true, true]));
        assert!(!ship_ok(&[true, true, false, true]));
        assert!(!ship_ok(&[true, true, true]));
    }

    #[test]
    fn empty_clamp_batch() {
        assert_eq!(reject_empty("  "), Err("empty"));
        assert_eq!(clamp_u32(3, 2), Err("over-max"));
        assert_eq!(clamp_u32(1, 2).unwrap(), 1);
        assert_eq!(batch_topics(&[]), Err("empty-batch"));
        assert_eq!(batch_topics(&["token-theft"]), Err("ethics-deny"));
        assert_eq!(batch_topics(&["pkce-s256", "delivery-gate"]).unwrap(), 2);
    }
}
