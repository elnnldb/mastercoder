//! Lab 07-02 — DLP detections on fixture events
//!
//! **WHY:** Detection logic on synthetic volume/destination/sensitivity.
//! **WORKED EXAMPLE:** Alert when confidential+ leaves via personal_cloud/usb or huge after-hours.
//! **HARD MODE:** Wipe; rebuild `exfil_alert`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_07_01_dlp_fixture_events::DlpEvent;

const LARGE_BYTES: u64 = 10_000_000;

pub fn exfil_alert(e: &DlpEvent) -> Option<&'static str> {
    let sensitive = matches!(e.sensitivity.as_str(), "confidential" | "restricted");
    let risky_dest = matches!(e.destination.as_str(), "personal_cloud" | "usb" | "email_external");
    if sensitive && risky_dest {
        return Some("SENSITIVE_TO_RISKY_DEST");
    }
    if e.after_hours && e.bytes >= LARGE_BYTES {
        return Some("AFTER_HOURS_LARGE_TRANSFER");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_to_cloud() {
        let e = DlpEvent {
            user: "bob".into(),
            bytes: 1000,
            destination: "personal_cloud".into(),
            sensitivity: "confidential".into(),
            after_hours: false,
        };
        assert_eq!(exfil_alert(&e), Some("SENSITIVE_TO_RISKY_DEST"));
    }

    #[test]
    fn after_hours_volume() {
        let e = DlpEvent {
            user: "bob".into(),
            bytes: 20_000_000,
            destination: "corp_share".into(),
            sensitivity: "internal".into(),
            after_hours: true,
        };
        assert_eq!(exfil_alert(&e), Some("AFTER_HOURS_LARGE_TRANSFER"));
    }

    #[test]
    fn benign() {
        let e = DlpEvent {
            user: "bob".into(),
            bytes: 100,
            destination: "corp_share".into(),
            sensitivity: "internal".into(),
            after_hours: false,
        };
        assert_eq!(exfil_alert(&e), None);
    }
}
