//! Adversarial path jail escape checks (host façade).

pub fn jail_join(jail: &str, user: &str) -> Result<String, &'static str> {
    if jail.is_empty() || user.is_empty() {
        return Err("empty");
    }
    let u = user.to_ascii_lowercase();
    if u.contains('\0') || u.starts_with("\\\\.") || u.starts_with("\\\\?") {
        return Err("device-path");
    }
    let norm = user.replace('\\', "/");
    let mut stack = Vec::new();
    for part in norm.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if stack.is_empty() {
                return Err("escape");
            }
            stack.pop();
            continue;
        }
        stack.push(part.to_string());
    }
    Ok(format!("{}/{}", jail.trim_end_matches(['/','\\']), stack.join("/")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_path() {
        assert_eq!(jail_join("C:/j", "a/b").unwrap(), "C:/j/a/b");
    }

    #[test]
    fn escapes_closed() {
        assert_eq!(jail_join("C:/j", "../x"), Err("escape"));
        assert_eq!(jail_join("C:/j", "\\\\.\\pipe\\a"), Err("device-path"));
    }
}
