//! Lab 06-02 — Retry / idempotency hooks
//!
//! **WHY:** Retries are unsafe on non-idempotent methods unless the caller
//! supplies an Idempotency-Key. SDKs must encode that policy.
//! **WORKED EXAMPLE:** decide retry eligibility from method + key + status.
//! **HARD MODE:** rebuild; cite RFC 9110 safe/idempotent methods.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Put,
    Post,
    Delete,
}

impl Method {
    pub fn is_idempotent(self) -> bool {
        matches!(self, Method::Get | Method::Put | Method::Delete)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub method: Method,
    pub idempotency_key: Option<String>,
    pub status: u16,
}

pub fn should_retry(a: &Attempt, attempt_n: u32, max: u32) -> bool {
    if attempt_n >= max {
        return false;
    }
    let transient = matches!(a.status, 408 | 425 | 429 | 500 | 502 | 503 | 504);
    if !transient {
        return false;
    }
    a.method.is_idempotent() || a.idempotency_key.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_retries_on_503() {
        let a = Attempt {
            method: Method::Get,
            idempotency_key: None,
            status: 503,
        };
        assert!(should_retry(&a, 0, 3));
    }

    #[test]
    fn post_without_key_no_retry() {
        let a = Attempt {
            method: Method::Post,
            idempotency_key: None,
            status: 503,
        };
        assert!(!should_retry(&a, 0, 3));
    }

    #[test]
    fn post_with_key_retries() {
        let a = Attempt {
            method: Method::Post,
            idempotency_key: Some("k1".into()),
            status: 503,
        };
        assert!(should_retry(&a, 1, 3));
        assert!(!should_retry(&a, 3, 3));
    }
}
