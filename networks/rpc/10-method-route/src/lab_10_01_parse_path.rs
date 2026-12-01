//! Lab 10-01 — Parse gRPC method path
//!
//! **WHY:** Bad paths must not fall through to a default handler.
//! **HARD MODE:** Wipe; rebuild parse_method_path.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodPath {
    pub service: String,
    pub method: String,
}

pub fn parse_method_path(path: &str) -> Result<MethodPath, &'static str> {
    let p = path.strip_prefix('/').ok_or("need-slash")?;
    let (service, method) = p.split_once('/').ok_or("need-service-method")?;
    if service.is_empty() || method.is_empty() || method.contains('/') {
        return Err("bad-path");
    }
    Ok(MethodPath {
        service: service.into(),
        method: method.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let m = parse_method_path("/pkg.Greeter/SayHello").unwrap();
        assert_eq!(m.service, "pkg.Greeter");
        assert_eq!(m.method, "SayHello");
    }

    #[test]
    fn rejects() {
        assert!(parse_method_path("pkg.Greeter/SayHello").is_err());
        assert!(parse_method_path("/pkg.Greeter/").is_err());
        assert!(parse_method_path("/a/b/c").is_err());
    }
}
