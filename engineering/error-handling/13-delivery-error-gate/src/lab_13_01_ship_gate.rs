//! Lab 13-01 — Error-handling delivery gate
//!
//! **WHY:** Shipping without redaction/retry budgets recreates SEV1s.
//! **WORKED EXAMPLE:** Checklist flags must all be true.
//! **HARD MODE:** Partial flags fail closed.
//!
//! Failure modes: ship-without-redaction · missing-breaker · no-errno-map

#[derive(Debug, Clone, Copy, Default)]
pub struct ErrorShipFlags {
    pub typed_errors: bool,
    pub context_chain: bool,
    pub retry_budget: bool,
    pub redaction: bool,
    pub envelopes: bool,
    pub breaker: bool,
}

pub fn gate(f: ErrorShipFlags) -> bool {
    f.typed_errors
        && f.context_chain
        && f.retry_budget
        && f.redaction
        && f.envelopes
        && f.breaker
}

pub fn missing(f: ErrorShipFlags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.typed_errors {
        m.push("typed_errors");
    }
    if !f.context_chain {
        m.push("context_chain");
    }
    if !f.retry_budget {
        m.push("retry_budget");
    }
    if !f.redaction {
        m.push("redaction");
    }
    if !f.envelopes {
        m.push("envelopes");
    }
    if !f.breaker {
        m.push("breaker");
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_on() {
        let f = ErrorShipFlags {
            typed_errors: true,
            context_chain: true,
            retry_budget: true,
            redaction: true,
            envelopes: true,
            breaker: true,
        };
        assert!(gate(f));
        assert!(missing(f).is_empty());
    }

    #[test]
    fn partial_closed() {
        let f = ErrorShipFlags {
            typed_errors: true,
            context_chain: true,
            retry_budget: true,
            redaction: false,
            envelopes: true,
            breaker: true,
        };
        assert!(!gate(f));
        assert_eq!(missing(f), vec!["redaction"]);
    }
}
