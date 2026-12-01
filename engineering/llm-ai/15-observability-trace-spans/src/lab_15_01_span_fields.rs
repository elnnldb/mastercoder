//! Lab 15-01 — Prompt / completion span fields
//!
//! **WHY:** OpenTelemetry GenAI conventions sketch: span attrs for LLM calls.
//! **WORKED EXAMPLE:** GenAiSpan with model, token counts, operation.
//! **HARD MODE:** Wipe; rebuild span builder.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenAiSpan {
    pub operation: String, // e.g. "chat"
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub prompt_preview: String,
    pub completion_preview: String,
}

pub fn build_span(
    operation: &str,
    model: &str,
    input_tokens: u64,
    output_tokens: u64,
    prompt: &str,
    completion: &str,
    preview_chars: usize,
) -> GenAiSpan {
    GenAiSpan {
        operation: operation.into(),
        model: model.into(),
        input_tokens,
        output_tokens,
        prompt_preview: prompt.chars().take(preview_chars).collect(),
        completion_preview: completion.chars().take(preview_chars).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_fields() {
        let s = build_span("chat", "toy-1", 10, 5, "hello world", "hi there", 5);
        assert_eq!(s.operation, "chat");
        assert_eq!(s.model, "toy-1");
        assert_eq!(s.input_tokens, 10);
        assert_eq!(s.prompt_preview, "hello");
        assert_eq!(s.completion_preview, "hi th");
    }
}
