pub fn keep_dockerfile(name: &str) -> bool {
    name == "Dockerfile" || name.starts_with("Dockerfile.")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(keep_dockerfile("Dockerfile")); }
    #[test]
    fn n() { assert!(!keep_dockerfile("docker-compose.yml")); }
}
