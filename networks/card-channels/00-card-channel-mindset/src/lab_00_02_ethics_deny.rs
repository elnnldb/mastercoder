//! Lab 00-02 — Ethics deny list for card-channel track
//! Failure modes: ethics-deny · empty-topic · ship-partial

pub fn deny_lab_topic(topic: &str) -> Result<(), &'static str> {
    match topic.trim() {
        "atr-parse"
        | "apdu-encode"
        | "apdu-decode"
        | "t0-procedure"
        | "t1-lrc"
        | "swp-frame-validate"
        | "spi-framing"
        | "uart-atpdu"
        | "gpi-timing"
        | "gp-select-validate"
        | "channel-demux" => Ok(()),
        "card-clone"
        | "relay-attack"
        | "se-key-extract"
        | "dump-and-replay-magstripe"
        | "emv-relay-kit" => Err("ethics-deny"),
        "" => Err("empty-topic"),
        _ => Err("unknown-topic"),
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ShipFlags {
    pub parse_only: bool,
    pub named_failures: bool,
    pub no_live_hw_clone: bool,
    pub ethics_reviewed: bool,
}

pub fn ship_ok(f: ShipFlags) -> bool {
    f.parse_only && f.named_failures && f.no_live_hw_clone && f.ethics_reviewed
}

pub fn missing(f: ShipFlags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.parse_only {
        m.push("parse_only");
    }
    if !f.named_failures {
        m.push("named_failures");
    }
    if !f.no_live_hw_clone {
        m.push("no_live_hw_clone");
    }
    if !f.ethics_reviewed {
        m.push("ethics_reviewed");
    }
    m
}

pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() {
        Err("empty")
    } else {
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_defensive() {
        assert!(deny_lab_topic("apdu-encode").is_ok());
        assert!(deny_lab_topic("t1-lrc").is_ok());
        assert_eq!(deny_lab_topic("card-clone"), Err("ethics-deny"));
        assert_eq!(deny_lab_topic("relay-attack"), Err("ethics-deny"));
        assert_eq!(deny_lab_topic("se-key-extract"), Err("ethics-deny"));
    }

    #[test]
    fn ship_gate() {
        let ok = ShipFlags {
            parse_only: true,
            named_failures: true,
            no_live_hw_clone: true,
            ethics_reviewed: true,
        };
        assert!(ship_ok(ok));
        assert!(missing(ok).is_empty());
        let bad = ShipFlags {
            parse_only: true,
            ..ShipFlags::default()
        };
        assert!(!ship_ok(bad));
        assert!(missing(bad).contains(&"ethics_reviewed"));
    }

    #[test]
    fn empty_topic() {
        assert_eq!(deny_lab_topic(""), Err("empty-topic"));
        assert_eq!(reject_empty("  "), Err("empty"));
    }
}
