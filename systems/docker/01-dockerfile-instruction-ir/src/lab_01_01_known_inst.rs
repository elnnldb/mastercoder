pub fn known(inst: &str) -> bool {
    matches!(
        inst.to_ascii_uppercase().as_str(),
        "FROM" | "RUN" | "COPY" | "ADD" | "CMD" | "ENTRYPOINT" | "ENV" | "ARG"
            | "USER" | "WORKDIR" | "EXPOSE" | "VOLUME" | "LABEL" | "HEALTHCHECK"
            | "SHELL" | "STOPSIGNAL" | "ONBUILD"
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(known("FROM")); assert!(known("copy")); }
    #[test]
    fn n() { assert!(!known("FOO")); }
}
