//! Lab 01-02 — Domain error enum + Error trait
//!
//! **WHY:** Typed variants enable match-based recovery without string parsing.
//! **WORKED EXAMPLE:** AppError with Display + std::error::Error.
//! **HARD MODE:** No thiserror/anyhow; hand-roll traits.
//!
//! Failure modes: stringly-match · missing-Display · non-exhaustive-recovery

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    NotFound { resource: String },
    Conflict { resource: String },
    RateLimited { retry_after_ms: u64 },
    Validation { field: String, detail: String },
    Internal { ticket: String },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound { resource } => write!(f, "not_found:{resource}"),
            AppError::Conflict { resource } => write!(f, "conflict:{resource}"),
            AppError::RateLimited { retry_after_ms } => {
                write!(f, "rate_limited:retry_after_ms={retry_after_ms}")
            }
            AppError::Validation { field, detail } => write!(f, "validation:{field}:{detail}"),
            AppError::Internal { ticket } => write!(f, "internal:ticket={ticket}"),
        }
    }
}

impl std::error::Error for AppError {}

pub fn recovery(e: &AppError) -> &'static str {
    match e {
        AppError::NotFound { .. } => "return-404",
        AppError::Conflict { .. } => "return-409",
        AppError::RateLimited { .. } => "backoff-retry",
        AppError::Validation { .. } => "fix-request",
        AppError::Internal { .. } => "page-oncall",
    }
}

pub fn public_safe(e: &AppError) -> bool {
    !matches!(e, AppError::Internal { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_stable() {
        let e = AppError::RateLimited { retry_after_ms: 500 };
        assert_eq!(e.to_string(), "rate_limited:retry_after_ms=500");
        assert_eq!(recovery(&e), "backoff-retry");
    }

    #[test]
    fn internal_not_public() {
        let e = AppError::Internal {
            ticket: "INC-9".into(),
        };
        assert!(!public_safe(&e));
        assert!(e.to_string().contains("INC-9"));
    }

    #[test]
    fn trait_object() {
        let e: Box<dyn std::error::Error> = Box::new(AppError::Validation {
            field: "email".into(),
            detail: "bad-format".into(),
        });
        assert!(e.to_string().contains("email"));
    }
}
