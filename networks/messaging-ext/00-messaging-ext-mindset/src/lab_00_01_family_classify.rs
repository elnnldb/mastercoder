//! Lab 00-01 — Classify messaging families
//!
//! **WHY:** "Other" messaging spans email, brokers, social, push, and financial wires.
//! **WORKED EXAMPLE:** Map labels → family; reject unknown fail-closed.
//! **HARD MODE:** Wipe; rebuild classifier.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Email,
    Broker,
    Social,
    Push,
    Financial,
}

pub fn classify(label: &str) -> Option<Family> {
    match label {
        "smtp" | "imap" | "mime" | "email" => Some(Family::Email),
        "stomp" | "nats" | "kafka" | "jms" | "broker" => Some(Family::Broker),
        "matrix" | "activitypub" | "irc" | "social" => Some(Family::Social),
        "webpush" | "vapid" | "apns" | "fcm" | "push" => Some(Family::Push),
        "fix" | "financial" => Some(Family::Financial),
        "rcs" | "mm4" => Some(Family::Email), // MM4 is email-interconnect shaped
        _ => None,
    }
}

pub fn primary_framing(family: Family) -> &'static str {
    match family {
        Family::Email => "text-command",
        Family::Broker => "frame-or-line",
        Family::Social => "line-or-json",
        Family::Push => "http-envelope",
        Family::Financial => "soh-tag-value",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_core_labels() {
        assert_eq!(classify("smtp"), Some(Family::Email));
        assert_eq!(classify("nats"), Some(Family::Broker));
        assert_eq!(classify("matrix"), Some(Family::Social));
        assert_eq!(classify("webpush"), Some(Family::Push));
        assert_eq!(classify("fix"), Some(Family::Financial));
        assert!(classify("spam-kit").is_none());
    }

    #[test]
    fn framing_hints() {
        assert_eq!(primary_framing(Family::Financial), "soh-tag-value");
        assert_eq!(primary_framing(Family::Push), "http-envelope");
    }
}
