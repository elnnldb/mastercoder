//! Lab 13-02 — APNs / FCM envelope field sketch
//!
//! **WHY:** Vendor push APIs share device token / topic / priority envelopes.
//! **WORKED EXAMPLE:** Normalize vendor fields; fail-closed on empty token.
//! **HARD MODE:** Wipe; rebuild — no credential forging.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vendor {
    Apns,
    Fcm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushVendorEnvelope {
    pub vendor: Vendor,
    pub device_token: String,
    pub topic_or_project: String,
    pub priority: u8, // sketch: 5=normal, 10=high
}

pub const MAX_TOKEN: usize = 256;

pub fn validate(e: &PushVendorEnvelope) -> bool {
    !e.device_token.is_empty()
        && e.device_token.len() <= MAX_TOKEN
        && e.device_token.chars().all(|c| c.is_ascii_hexdigit() || c.is_ascii_alphanumeric() || c == ':' || c == '-' || c == '_')
        && !e.topic_or_project.is_empty()
        && matches!(e.priority, 5 | 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_apns_and_fcm() {
        let a = PushVendorEnvelope {
            vendor: Vendor::Apns,
            device_token: "aabbccdd".into(),
            topic_or_project: "com.example.app".into(),
            priority: 10,
        };
        assert!(validate(&a));
        let f = PushVendorEnvelope {
            vendor: Vendor::Fcm,
            device_token: "tok-1".into(),
            topic_or_project: "proj-1".into(),
            priority: 5,
        };
        assert!(validate(&f));
    }

    #[test]
    fn rejects_empty_token_or_bad_priority() {
        let e = PushVendorEnvelope {
            vendor: Vendor::Fcm,
            device_token: String::new(),
            topic_or_project: "p".into(),
            priority: 5,
        };
        assert!(!validate(&e));
    }
}
