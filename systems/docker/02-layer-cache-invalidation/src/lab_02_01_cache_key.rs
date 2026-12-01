pub fn cache_key(parent: &str, inst: &str) -> String {
    format!("{parent}|{inst}")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable() { assert_eq!(cache_key("p", "RUN x"), "p|RUN x"); }
    #[test]
    fn differ() { assert_ne!(cache_key("p", "RUN x"), cache_key("p", "RUN y")); }
}
