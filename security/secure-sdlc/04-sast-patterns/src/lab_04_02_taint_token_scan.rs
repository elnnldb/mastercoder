//! Lab 04-02 — Taint-ish token stream scan
//!
//! **WHY:** Lightweight SAST over tokens: SOURCE near SINK without sanitizer → finding.
//! **WORKED EXAMPLE:** USER_INPUT ... EXEC without SANITIZE → HIGH.
//! **HARD MODE:** Rebuild window scan from token rules.
//! DEFENSIVE ONLY — findings for gates, not attack recipes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    UserInput,
    Sanitize,
    Exec,
    Eval,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: &'static str,
}

pub fn scan_tokens(tokens: &[Tok]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut seen_source = false;
    let mut sanitized = false;
    for t in tokens {
        match t {
            Tok::UserInput => {
                seen_source = true;
                sanitized = false;
            }
            Tok::Sanitize => {
                if seen_source {
                    sanitized = true;
                }
            }
            Tok::Exec | Tok::Eval => {
                if seen_source && !sanitized {
                    out.push(Finding {
                        rule: "source_to_sink_unsanitized",
                        severity: "HIGH",
                    });
                }
                seen_source = false;
                sanitized = false;
            }
            Tok::Other => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsanitized_flagged() {
        let toks = [Tok::UserInput, Tok::Other, Tok::Exec];
        let f = scan_tokens(&toks);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, "HIGH");
    }

    #[test]
    fn sanitized_ok() {
        let toks = [Tok::UserInput, Tok::Sanitize, Tok::Exec];
        assert!(scan_tokens(&toks).is_empty());
    }
}
