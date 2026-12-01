//! Compile path/method rules → priority matcher.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub path: String,      // exact or prefix*
    pub methods: Vec<String>,
    pub name: String,
    pub decl_order: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match { pub name: String }

fn specificity(path: &str) -> (u8, usize) {
    if path.ends_with('*') { (0, path.len()) } else { (1, path.len()) }
}

pub fn compile(mut rules: Vec<Rule>) -> Result<Vec<Rule>, &'static str> {
    if rules.is_empty() { return Err("empty-rules"); }
    for r in &rules {
        if r.path.is_empty() || r.name.is_empty() { return Err("empty-field"); }
        if r.methods.is_empty() { return Err("empty-methods"); }
    }
    rules.sort_by(|a, b| {
        let sa = specificity(&a.path);
        let sb = specificity(&b.path);
        sb.cmp(&sa).then(a.decl_order.cmp(&b.decl_order))
    });
    Ok(rules)
}

pub fn r#match(rules: &[Rule], method: &str, path: &str) -> Result<Match, &'static str> {
    for r in rules {
        let path_ok = if let Some(prefix) = r.path.strip_suffix('*') {
            path.starts_with(prefix)
        } else {
            path == r.path
        };
        if path_ok && r.methods.iter().any(|m| m.eq_ignore_ascii_case(method)) {
            return Ok(Match { name: r.name.clone() });
        }
    }
    Err("no-match")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specificity_wins() {
        let rules = compile(vec![
            Rule { path: "/api/*".into(), methods: vec!["GET".into()], name: "wild".into(), decl_order: 0 },
            Rule { path: "/api/v1".into(), methods: vec!["GET".into()], name: "exact".into(), decl_order: 1 },
        ]).unwrap();
        assert_eq!(r#match(&rules, "GET", "/api/v1").unwrap().name, "exact");
    }

    #[test]
    fn method_and_miss() {
        let rules = compile(vec![
            Rule { path: "/x".into(), methods: vec!["POST".into()], name: "p".into(), decl_order: 0 },
        ]).unwrap();
        assert_eq!(r#match(&rules, "GET", "/x"), Err("no-match"));
    }
}
