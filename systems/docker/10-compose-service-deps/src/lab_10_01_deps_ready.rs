pub fn deps_ready(deps: &[(&str, bool)], require_healthy: bool) -> bool {
    deps.iter().all(|(_, up)| *up) && (!require_healthy || deps.iter().all(|(_, h)| *h))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(deps_ready(&[("db", true)], true)); }
    #[test]
    fn n() { assert!(!deps_ready(&[("db", false)], true)); }
}
