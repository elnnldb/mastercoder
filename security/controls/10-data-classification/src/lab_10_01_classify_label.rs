//! Lab 10-01 — Classify data labels
//!
//! **WHY:** Classification drives encryption, access, retention.
//! **WORKED EXAMPLE:** SSN → restricted; marketing blurb → public.
//! **HARD MODE:** Rebuild classifier rules.
//! DEFENSIVE ONLY.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Classification {
    Public = 0,
    Internal = 1,
    Confidential = 2,
    Restricted = 3,
}

fn field_rules() -> HashMap<&'static str, Classification> {
    HashMap::from([
        ("ssn", Classification::Restricted),
        ("email", Classification::Confidential),
        ("user_id", Classification::Internal),
        ("headline", Classification::Public),
    ])
}

pub fn classify_field(name: &str) -> Classification {
    *field_rules()
        .get(name.to_ascii_lowercase().as_str())
        .unwrap_or(&Classification::Internal)
}

pub fn highest(labels: &[Classification]) -> Classification {
    labels.iter().copied().max().unwrap_or(Classification::Internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields() {
        assert_eq!(classify_field("ssn"), Classification::Restricted);
        assert_eq!(classify_field("headline"), Classification::Public);
    }

    #[test]
    fn highest_label() {
        assert_eq!(
            highest(&[Classification::Public, Classification::Confidential]),
            Classification::Confidential
        );
    }
}
