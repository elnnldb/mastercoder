//! Lab 12-01 — Negative tests as first-class
//!
//! **WHY:** Security tests are negative cases — malformed / unauthorized must fail closed.
//! **WORKED EXAMPLE:** Catalog of NegativeCase records drives the suite.
//! **HARD MODE:** Rebuild runner from case table alone.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NegativeCase {
    pub id: &'static str,
    pub input: &'static str,
    pub expect_status: u16,
}

pub fn catalog() -> Vec<NegativeCase> {
    vec![
        NegativeCase {
            id: "empty_body",
            input: "",
            expect_status: 400,
        },
        NegativeCase {
            id: "oversized",
            input: "x", // length checked separately
            expect_status: 413,
        },
        NegativeCase {
            id: "bad_json",
            input: "{not-json",
            expect_status: 400,
        },
        NegativeCase {
            id: "sql_meta",
            input: "1; DROP TABLE users",
            expect_status: 400,
        },
    ]
}

/// Toy validator: empty/bad JSON/SQL meta → 400; len>64 → 413; else 200.
pub fn handle(input: &str) -> u16 {
    if input.is_empty() || input.starts_with('{') && !input.ends_with('}') {
        return 400;
    }
    if input.len() > 64 {
        return 413;
    }
    if input.contains(';') || input.to_ascii_uppercase().contains("DROP ") {
        return 400;
    }
    200
}

pub fn run_suite(cases: &[NegativeCase]) -> Vec<&'static str> {
    cases
        .iter()
        .filter(|c| {
            let input = if c.id == "oversized" {
                "x".repeat(100)
            } else {
                c.input.to_string()
            };
            handle(&input) != c.expect_status
        })
        .map(|c| c.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_green() {
        assert!(run_suite(&catalog()).is_empty());
    }

    #[test]
    fn drop_rejected() {
        assert_eq!(handle("1; DROP TABLE users"), 400);
    }
}
