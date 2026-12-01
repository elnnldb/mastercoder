//! Lab 06-01 — Retry classification
//!
//! **WHY:** Retrying auth failures amplifies lockouts; skipping timeouts burns SLO.
//! **WORKED EXAMPLE:** Classifier with explicit fatal/retryable sets.
//! **HARD MODE:** Unknown codes fail closed (no retry).
//!
//! Failure modes: retry-fatal · unknown-as-retry · empty-code

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Retryable,
    Fatal,
}

pub fn classify(code: &str) -> Result<Class, &'static str> {
    match code {
        "TIMEOUT" | "UNAVAILABLE" | "EAGAIN" | "429" => Ok(Class::Retryable),
        "AUTH" | "FORBIDDEN" | "VALIDATION" | "NOT_FOUND" | "400" | "401" | "403" | "404" => {
            Ok(Class::Fatal)
        }
        "" => Err("empty-code"),
        _ => Err("unknown-code"),
    }
}

pub fn should_retry(code: &str, attempt: u32, max: u32) -> Result<bool, &'static str> {
    if max == 0 {
        return Err("zero-budget");
    }
    match classify(code)? {
        Class::Fatal => Ok(false),
        Class::Retryable => Ok(attempt < max),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retryable_and_fatal() {
        assert_eq!(classify("TIMEOUT").unwrap(), Class::Retryable);
        assert_eq!(classify("AUTH").unwrap(), Class::Fatal);
        assert!(!should_retry("AUTH", 0, 3).unwrap());
        assert!(should_retry("429", 1, 3).unwrap());
        assert!(!should_retry("429", 3, 3).unwrap());
    }

    #[test]
    fn unknown_closed() {
        assert_eq!(classify("TEAPOT"), Err("unknown-code"));
        assert_eq!(should_retry("", 0, 3), Err("empty-code"));
        assert_eq!(should_retry("TIMEOUT", 0, 0), Err("zero-budget"));
    }
}
