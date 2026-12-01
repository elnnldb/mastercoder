//! Lab 08-01 — Encoder presence check (defensive review)
//!
//! **WHY:** Review whether sinks declare an encoder — not how to inject payloads.
//! **WORKED EXAMPLE:** template sink must name an encoder (html/json/url).
//! **HARD MODE:** Wipe; rebuild encoder gate.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SinkPolicy {
    pub name: String,
    pub encoder: Option<String>,
}

pub fn encoder_ok(sink: &SinkPolicy) -> bool {
    matches!(
        sink.encoder.as_deref(),
        Some("html") | Some("json") | Some("url") | Some("attr")
    )
}

pub fn sinks_missing_encoder(sinks: &[SinkPolicy]) -> Vec<&SinkPolicy> {
    sinks.iter().filter(|s| !encoder_ok(s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_encoder_ok() {
        assert!(encoder_ok(&SinkPolicy {
            name: "profile_bio".into(),
            encoder: Some("html".into()),
        }));
    }

    #[test]
    fn missing_flagged() {
        let sinks = vec![
            SinkPolicy {
                name: "bio".into(),
                encoder: Some("html".into()),
            },
            SinkPolicy {
                name: "raw_note".into(),
                encoder: None,
            },
        ];
        let bad = sinks_missing_encoder(&sinks);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].name, "raw_note");
    }
}
