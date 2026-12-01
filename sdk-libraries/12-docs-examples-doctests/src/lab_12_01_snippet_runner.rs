//! Lab 12-01 — Snippet runner
//!
//! **WHY:** Doctests / examples are contracts. A runner executes snippets and
//! compares stdout to expected — rustdoc mindset without invoking rustdoc.
//! **WORKED EXAMPLE:** Snippet { code outcomes } with pass/fail.
//! **HARD MODE:** rebuild; fail on panic markers.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    pub name: String,
    pub code: String,
    pub expected_stdout: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnippetResult {
    pub name: String,
    pub ok: bool,
    pub actual: String,
}

/// Teaching stand-in: "execute" by interpreting tiny DSL lines `print <text>`.
pub fn run_snippet(s: &Snippet) -> SnippetResult {
    let mut out = String::new();
    for line in s.code.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("print ") {
            out.push_str(rest);
            out.push('\n');
        } else if line == "panic" {
            return SnippetResult {
                name: s.name.clone(),
                ok: false,
                actual: "panic".into(),
            };
        }
    }
    let actual = out.trim_end().to_string();
    SnippetResult {
        name: s.name.clone(),
        ok: actual == s.expected_stdout,
        actual,
    }
}

pub fn run_all(snips: &[Snippet]) -> (usize, usize) {
    let mut pass = 0;
    let mut fail = 0;
    for s in snips {
        if run_snippet(s).ok {
            pass += 1;
        } else {
            fail += 1;
        }
    }
    (pass, fail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_matching_stdout() {
        let s = Snippet {
            name: "hello".into(),
            code: "print hello\nprint world".into(),
            expected_stdout: "hello\nworld".into(),
        };
        let r = run_snippet(&s);
        assert!(r.ok);
    }

    #[test]
    fn fails_on_panic() {
        let s = Snippet {
            name: "boom".into(),
            code: "panic".into(),
            expected_stdout: "".into(),
        };
        assert!(!run_snippet(&s).ok);
        assert_eq!(run_all(&[s]), (0, 1));
    }
}
