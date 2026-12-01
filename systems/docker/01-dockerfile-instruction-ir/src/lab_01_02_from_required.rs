pub fn from_first(lines: &[&str]) -> bool {
    lines
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .next()
        .map(|s| s.to_ascii_uppercase().starts_with("FROM "))
        .unwrap_or(false)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(from_first(&["FROM alpine", "RUN true"])); }
    #[test]
    fn n() { assert!(!from_first(&["RUN true"])); }
}
