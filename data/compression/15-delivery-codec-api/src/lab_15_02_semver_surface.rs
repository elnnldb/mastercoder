//! Lab 15-02 — Public surface versioning sketch

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiVersion {
    pub major: u16,
    pub minor: u16,
}

pub const CURRENT: ApiVersion = ApiVersion { major: 1, minor: 0 };

pub fn compatible(client: ApiVersion, lib: ApiVersion) -> bool {
    client.major == lib.major && client.minor <= lib.minor
}

/// Stable exported names for the codec API.
pub fn public_items() -> &'static [&'static str] {
    &["Codec", "Identity", "ApiVersion", "CURRENT"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_and_surface() {
        assert!(compatible(ApiVersion { major: 1, minor: 0 }, CURRENT));
        assert!(!compatible(ApiVersion { major: 2, minor: 0 }, CURRENT));
        assert!(public_items().contains(&"Codec"));
    }
}
