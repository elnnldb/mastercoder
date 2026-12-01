//! Lab 03-01 — Typed error enum (thiserror-style without deps)
//!
//! **WHY:** Stringly errors force consumers to parse messages. Typed variants
//! enable match, retry decisions, and stable docs.
//! **WORKED EXAMPLE:** `SdkError` with Display + Error trait.
//! **HARD MODE:** rebuild; no `thiserror` / `anyhow` crates.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SdkError {
    NotFound { resource: String },
    RateLimited { retry_after_ms: u64 },
    Auth { reason: String },
    Transport { message: String },
    Unexpected { message: String },
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SdkError::NotFound { resource } => write!(f, "not found: {resource}"),
            SdkError::RateLimited { retry_after_ms } => {
                write!(f, "rate limited; retry after {retry_after_ms}ms")
            }
            SdkError::Auth { reason } => write!(f, "auth failed: {reason}"),
            SdkError::Transport { message } => write!(f, "transport: {message}"),
            SdkError::Unexpected { message } => write!(f, "unexpected: {message}"),
        }
    }
}

impl std::error::Error for SdkError {}

pub fn is_retryable(e: &SdkError) -> bool {
    matches!(e, SdkError::RateLimited { .. } | SdkError::Transport { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_retry() {
        let e = SdkError::RateLimited { retry_after_ms: 250 };
        assert!(e.to_string().contains("250"));
        assert!(is_retryable(&e));
        assert!(!is_retryable(&SdkError::NotFound {
            resource: "user/1".into()
        }));
    }

    #[test]
    fn error_trait_object() {
        let e: Box<dyn std::error::Error> = Box::new(SdkError::Auth {
            reason: "expired".into(),
        });
        assert!(e.to_string().contains("expired"));
    }
}
