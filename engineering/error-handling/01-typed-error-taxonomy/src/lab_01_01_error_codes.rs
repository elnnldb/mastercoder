//! Lab 01-01 — Stable error codes
//!
//! **WHY:** Message-only errors break clients and metrics cardinality explodes.
//! **WORKED EXAMPLE:** Code registry with retryable bit + HTTP hint.
//! **HARD MODE:** Rebuild registry; duplicate codes fail closed.
//!
//! Failure modes: duplicate-code · empty-code · unknown-code-lookup

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCode {
    pub code: String,
    pub retryable: bool,
    pub http_hint: u16,
}

#[derive(Debug, Default)]
pub struct CodeRegistry {
    by_code: BTreeMap<String, ErrorCode>,
}

impl CodeRegistry {
    pub fn register(&mut self, entry: ErrorCode) -> Result<(), &'static str> {
        if entry.code.trim().is_empty() {
            return Err("empty-code");
        }
        if !(100..600).contains(&entry.http_hint) {
            return Err("bad-http-hint");
        }
        if self.by_code.contains_key(&entry.code) {
            return Err("duplicate-code");
        }
        self.by_code.insert(entry.code.clone(), entry);
        Ok(())
    }

    pub fn lookup(&self, code: &str) -> Result<&ErrorCode, &'static str> {
        self.by_code.get(code).ok_or("unknown-code")
    }

    pub fn len(&self) -> usize {
        self.by_code.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> CodeRegistry {
        let mut r = CodeRegistry::default();
        r.register(ErrorCode {
            code: "AUTH_EXPIRED".into(),
            retryable: false,
            http_hint: 401,
        })
        .unwrap();
        r.register(ErrorCode {
            code: "UPSTREAM_TIMEOUT".into(),
            retryable: true,
            http_hint: 504,
        })
        .unwrap();
        r
    }

    #[test]
    fn register_and_lookup() {
        let r = sample();
        assert_eq!(r.len(), 2);
        assert!(r.lookup("UPSTREAM_TIMEOUT").unwrap().retryable);
        assert_eq!(r.lookup("AUTH_EXPIRED").unwrap().http_hint, 401);
    }

    #[test]
    fn duplicate_closed() {
        let mut r = sample();
        assert_eq!(
            r.register(ErrorCode {
                code: "AUTH_EXPIRED".into(),
                retryable: true,
                http_hint: 401,
            }),
            Err("duplicate-code")
        );
    }

    #[test]
    fn bad_inputs_closed() {
        let mut r = CodeRegistry::default();
        assert_eq!(
            r.register(ErrorCode {
                code: "  ".into(),
                retryable: false,
                http_hint: 400,
            }),
            Err("empty-code")
        );
        assert_eq!(
            r.register(ErrorCode {
                code: "X".into(),
                retryable: false,
                http_hint: 99,
            }),
            Err("bad-http-hint")
        );
        assert_eq!(r.lookup("NOPE"), Err("unknown-code"));
    }
}
