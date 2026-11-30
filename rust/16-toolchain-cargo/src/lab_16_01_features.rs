//! Lab 16-01 — Feature-flag mindset
//!
//! # Learn the hard way
//!
//! Real features live in Cargo.toml + `cfg!(feature = …)`. Keep defaults
//! lean; optional backends opt-in. This lab uses a runtime switch so tests
//! stay deterministic without rebuilds.

pub fn backend_name() -> &'static str {
    "local"
}

pub fn with_backend(cloud: bool) -> &'static str {
    if cloud {
        "cloud"
    } else {
        "local"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend() {
        assert_eq!(backend_name(), "local");
        assert_eq!(with_backend(true), "cloud");
        assert_eq!(with_backend(false), "local");
    }
}
