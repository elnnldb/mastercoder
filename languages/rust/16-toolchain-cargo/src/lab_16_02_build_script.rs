//! Lab 16-02 — build.rs codegen sketch
//!
//! # Learn the hard way
//!
//! `build.rs` writes to `OUT_DIR`; include! the generated file.
//! Here we sketch the string form you would emit — semver is a contract.

pub fn generated_version(major: u32, minor: u32, patch: u32) -> String {
    format!("{major}.{minor}.{patch}")
}

pub fn parse_semver(s: &str) -> Option<(u32, u32, u32)> {
    let mut parts = s.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gen() {
        assert_eq!(generated_version(1, 2, 3), "1.2.3");
        assert_eq!(parse_semver("1.2.3"), Some((1, 2, 3)));
    }
}
