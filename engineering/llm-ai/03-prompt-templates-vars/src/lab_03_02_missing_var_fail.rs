//! Lab 03-02 — Missing-var fail
//!
//! **WHY:** Silent empty substitution ships wrong prompts; fail closed.
//! **WORKED EXAMPLE:** Render returns Err on missing keys.
//! **HARD MODE:** Wipe; rebuild strict render.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingVar(pub String);

pub fn render_strict(
    template: &str,
    vars: &HashMap<&str, &str>,
) -> Result<String, MissingVar> {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        let Some(end) = rest.find("}}") else {
            out.push_str("{{");
            out.push_str(rest);
            return Ok(out);
        };
        let key = rest[..end].trim();
        let Some(val) = vars.get(key) else {
            return Err(MissingVar(key.to_string()));
        };
        out.push_str(val);
        rest = &rest[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_when_all_present() {
        let mut vars = HashMap::new();
        vars.insert("x", "1");
        assert_eq!(render_strict("n={{x}}", &vars).unwrap(), "n=1");
    }

    #[test]
    fn err_on_missing() {
        let vars = HashMap::new();
        assert_eq!(
            render_strict("Hello {{name}}", &vars),
            Err(MissingVar("name".into()))
        );
    }

    #[test]
    fn first_missing_wins() {
        let mut vars = HashMap::new();
        vars.insert("a", "A");
        assert_eq!(
            render_strict("{{a}} {{b}} {{c}}", &vars),
            Err(MissingVar("b".into()))
        );
    }
}
