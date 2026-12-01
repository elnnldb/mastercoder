//! Lab 15-01 — NameID → sub mapping
//!
//! **WHY:** Federated login needs a stable local subject derived from IdP NameID.
//! **WORKED EXAMPLE:** Map format+value → local sub; reject empty/unknown format.
//! **HARD MODE:** Wipe; rebuild map_nameid.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameIdFormat {
    Email,
    Persistent,
    Transient,
    Unknown,
}

pub fn map_nameid(format: NameIdFormat, value: &str) -> Result<String, &'static str> {
    if value.trim().is_empty() {
        return Err("empty_nameid");
    }
    match format {
        NameIdFormat::Email | NameIdFormat::Persistent => Ok(format!("sub:{value}")),
        NameIdFormat::Transient => Err("transient_not_linkable"),
        NameIdFormat::Unknown => Err("unknown_format"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_persistent_rejects_transient() {
        assert_eq!(
            map_nameid(NameIdFormat::Persistent, "abc").unwrap(),
            "sub:abc"
        );
        assert!(map_nameid(NameIdFormat::Transient, "abc").is_err());
        assert!(map_nameid(NameIdFormat::Email, " ").is_err());
    }
}
