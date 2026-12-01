//! Lab 14-01 — SCMS role map
//!
//! **WHY:** Registration, certificate, pseudonym, and linkage authorities differ.
//! **WORKED EXAMPLE:** Enum ScmsRole; describe capability labels.
//! **HARD MODE:** Wipe; rebuild ScmsRole + role_label alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScmsRole {
    Ra,  // Registration Authority
    Ca,  // Certificate Authority (enrollment-ish)
    Pca, // Pseudonym Certificate Authority
    La,  // Linkage Authority
}

pub fn role_label(r: ScmsRole) -> &'static str {
    match r {
        ScmsRole::Ra => "registration",
        ScmsRole::Ca => "enrollment-cert",
        ScmsRole::Pca => "pseudonym-cert",
        ScmsRole::La => "linkage",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(role_label(ScmsRole::Pca), "pseudonym-cert");
        assert_eq!(role_label(ScmsRole::La), "linkage");
    }
}
