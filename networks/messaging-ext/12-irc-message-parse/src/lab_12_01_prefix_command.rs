//! Lab 12-01 — IRC prefix + command parse
//!
//! **WHY:** IRC lines are [:prefix] COMMAND […] (RFC 1459/2812).
//! **WORKED EXAMPLE:** Split optional prefix and command token.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrcHead {
    pub prefix: Option<String>,
    pub command: String,
    pub rest: String,
}

pub fn parse_head(line: &str) -> Option<IrcHead> {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.is_empty() || line.len() > 512 {
        return None;
    }
    let (prefix, remainder) = if let Some(rest) = line.strip_prefix(':') {
        let (p, rem) = rest.split_once(' ')?;
        (Some(p.to_string()), rem)
    } else {
        (None, line)
    };
    let remainder = remainder.trim_start();
    let (command, rest) = match remainder.split_once(' ') {
        Some((c, r)) => (c, r),
        None => (remainder, ""),
    };
    if command.is_empty() {
        return None;
    }
    Some(IrcHead {
        prefix,
        command: command.to_string(),
        rest: rest.to_string(),
    })
}

pub fn is_numeric(command: &str) -> bool {
    command.len() == 3 && command.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_with_and_without_prefix() {
        let h = parse_head(":nick!u@h PRIVMSG #chan :hi\r\n").unwrap();
        assert_eq!(h.prefix.as_deref(), Some("nick!u@h"));
        assert_eq!(h.command, "PRIVMSG");
        assert_eq!(h.rest, "#chan :hi");

        let h = parse_head("PING :irc.example").unwrap();
        assert!(h.prefix.is_none());
        assert_eq!(h.command, "PING");
    }

    #[test]
    fn detects_numeric() {
        assert!(is_numeric("001"));
        assert!(!is_numeric("PRIVMSG"));
    }
}
