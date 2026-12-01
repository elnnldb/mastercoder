//! Lab 07-01 — DLP fixture event schema
//!
//! **WHY:** Insider exfil purple packs use synthetic DLP events defenders invent.
//! **WORKED EXAMPLE:** Event with bytes, destination class, sensitivity.
//! **HARD MODE:** Wipe; rebuild DlpEvent + validation.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DlpEvent {
    pub user: String,
    pub bytes: u64,
    pub destination: String, // e.g. personal_cloud | usb | corp_share
    pub sensitivity: String, // public | internal | confidential | restricted
    pub after_hours: bool,
}

pub fn valid_event(e: &DlpEvent) -> bool {
    !e.user.is_empty()
        && matches!(
            e.destination.as_str(),
            "personal_cloud" | "usb" | "corp_share" | "email_external"
        )
        && matches!(
            e.sensitivity.as_str(),
            "public" | "internal" | "confidential" | "restricted"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_ok() {
        let e = DlpEvent {
            user: "bob".into(),
            bytes: 50_000_000,
            destination: "personal_cloud".into(),
            sensitivity: "confidential".into(),
            after_hours: true,
        };
        assert!(valid_event(&e));
    }

    #[test]
    fn bad_destination() {
        let e = DlpEvent {
            user: "bob".into(),
            bytes: 1,
            destination: "unknown".into(),
            sensitivity: "public".into(),
            after_hours: false,
        };
        assert!(!valid_event(&e));
    }
}
