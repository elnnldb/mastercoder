//! Lab 03-01 — Mustache-like render
//!
//! **WHY:** Prompt templates inject variables without string soup.
//! **WORKED EXAMPLE:** Replace `{{name}}` from a map (known keys only).
//! **HARD MODE:** Wipe; rebuild render.

use std::collections::HashMap;

pub fn render(template: &str, vars: &HashMap<&str, &str>) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        if let Some(end) = rest.find("}}") {
            let key = rest[..end].trim();
            if let Some(val) = vars.get(key) {
                out.push_str(val);
            } else {
                // Leave unresolved as empty for this lab; 03-02 fails hard.
                out.push_str("");
            }
            rest = &rest[end + 2..];
        } else {
            out.push_str("{{");
            break;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_known_vars() {
        let mut vars = HashMap::new();
        vars.insert("name", "Ada");
        vars.insert("task", "summarize");
        assert_eq!(
            render("Hello {{name}}, please {{task}}.", &vars),
            "Hello Ada, please summarize."
        );
    }

    #[test]
    fn no_vars_passthrough() {
        let vars = HashMap::new();
        assert_eq!(render("static prompt", &vars), "static prompt");
    }
}
