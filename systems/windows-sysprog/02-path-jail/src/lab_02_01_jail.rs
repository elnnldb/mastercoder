//! Lab 02-01 — Path jail canonicalize
//! Failure modes: escape-dotdot · device-path · empty

pub fn canonicalize_jail(jail: &str, input: &str) -> Result<String, &'static str> {
    if jail.is_empty() || input.is_empty() { return Err("empty"); }
    let lower = input.to_ascii_lowercase();
    if lower.starts_with("\\\\?") || lower.starts_with("\\\\.") || lower.contains('\0') {
        return Err("device-path");
    }
    let normalized = input.replace('\\', "/");
    let mut stack: Vec<&str> = Vec::new();
    for part in normalized.split('/') {
        if part.is_empty() || part == "." { continue; }
        if part == ".." {
            if stack.is_empty() { return Err("escape-dotdot"); }
            stack.pop();
            continue;
        }
        stack.push(part);
    }
    let rel = stack.join("/");
    let mut out = jail.trim_end_matches(['/', '\\']).to_string();
    if !rel.is_empty() {
        out.push('/');
        out.push_str(&rel);
    }
    // ensure still under jail prefix
    if !out.starts_with(jail.trim_end_matches(['/', '\\'])) { return Err("escape-dotdot"); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok_and_escape() {
        assert_eq!(canonicalize_jail("C:/jail", "a/../b").unwrap(), "C:/jail/b");
        assert_eq!(canonicalize_jail("C:/jail", "../etc"), Err("escape-dotdot"));
        assert_eq!(canonicalize_jail("C:/jail", "\\\\.\\pipe\\x"), Err("device-path"));
    }
}
