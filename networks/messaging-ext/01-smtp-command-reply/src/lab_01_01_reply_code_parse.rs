//! Lab 01-01 — Parse SMTP reply codes
//!
//! **WHY:** Session state advances on 3-digit reply codes (RFC 5321).
//! **WORKED EXAMPLE:** Parse "250 OK" / "354 Start mail"; reject garbage.
//! **HARD MODE:** Wipe; rebuild parser — no injection kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    PositivePreliminary, // 1yz
    PositiveCompletion,  // 2yz
    PositiveIntermediate,// 3yz
    TransientNegative,   // 4yz
    PermanentNegative,   // 5yz
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub code: u16,
    pub text: String,
    pub severity: Severity,
}

pub fn parse_reply(line: &str) -> Option<Reply> {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.len() < 3 {
        return None;
    }
    let code: u16 = line.get(0..3)?.parse().ok()?;
    if !(100..600).contains(&code) {
        return None;
    }
    let text = if line.len() > 4 && (line.as_bytes()[3] == b' ' || line.as_bytes()[3] == b'-') {
        line[4..].to_string()
    } else if line.len() == 3 {
        String::new()
    } else {
        return None;
    };
    let severity = match code / 100 {
        1 => Severity::PositivePreliminary,
        2 => Severity::PositiveCompletion,
        3 => Severity::PositiveIntermediate,
        4 => Severity::TransientNegative,
        5 => Severity::PermanentNegative,
        _ => return None,
    };
    Some(Reply { code, text, severity })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_codes() {
        let r = parse_reply("220 mail.example.com ESMTP\r\n").unwrap();
        assert_eq!(r.code, 220);
        assert_eq!(r.severity, Severity::PositiveCompletion);

        let r = parse_reply("354 Start mail input; end with <CRLF>.<CRLF>").unwrap();
        assert_eq!(r.code, 354);
        assert_eq!(r.severity, Severity::PositiveIntermediate);

        let r = parse_reply("550 No such user").unwrap();
        assert_eq!(r.severity, Severity::PermanentNegative);
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_reply("OK").is_none());
        assert!(parse_reply("999 weird").is_none());
        assert!(parse_reply("250OK").is_none());
    }
}
