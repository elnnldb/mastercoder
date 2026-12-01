//! Lab 15-02 — Redact span fields
//!
//! **WHY:** Traces must not leak PII/secrets from prompts.
//! **WORKED EXAMPLE:** Redact email-like tokens in span previews.
//! **HARD MODE:** Wipe; rebuild redact_span.
//! **SAFETY:** Observability hygiene — defense in depth.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenAiSpan {
    pub prompt_preview: String,
    pub completion_preview: String,
}

pub fn redact_text(text: &str) -> String {
    text.split_whitespace()
        .map(|t| {
            if t.contains('@') && t.contains('.') {
                "[REDACTED]"
            } else {
                t
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn redact_span(span: &GenAiSpan) -> GenAiSpan {
    GenAiSpan {
        prompt_preview: redact_text(&span.prompt_preview),
        completion_preview: redact_text(&span.completion_preview),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_prompt_email() {
        let s = GenAiSpan {
            prompt_preview: "email ada@example.com".into(),
            completion_preview: "ok".into(),
        };
        let r = redact_span(&s);
        assert!(r.prompt_preview.contains("[REDACTED]"));
        assert!(!r.prompt_preview.contains("ada@"));
        assert_eq!(r.completion_preview, "ok");
    }
}
