//! Lab 08-02 — expansion purpose domain separation
//! Failure modes: purpose-mismatch · empty-purpose

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpandPurpose {
    PseudonymCert,
    Enrollment,
    /// Rejected — labs do not expand for linkage attacks
    LinkageAttack,
}

pub fn info_label(purpose: ExpandPurpose, index: u8) -> Result<Vec<u8>, &'static str> {
    match purpose {
        ExpandPurpose::PseudonymCert => Ok(vec![b'P', b'S', b'E', index]),
        ExpandPurpose::Enrollment => Ok(vec![b'E', b'N', b'R', index]),
        ExpandPurpose::LinkageAttack => Err("purpose-mismatch"),
    }
}

pub fn parse_purpose(s: &str) -> Result<ExpandPurpose, &'static str> {
    match s {
        "pse" | "pseudonym" => Ok(ExpandPurpose::PseudonymCert),
        "enroll" => Ok(ExpandPurpose::Enrollment),
        "link-attack" => Ok(ExpandPurpose::LinkageAttack),
        "" => Err("empty-purpose"),
        _ => Err("purpose-mismatch"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_differ() {
        let a = info_label(ExpandPurpose::PseudonymCert, 1).unwrap();
        let b = info_label(ExpandPurpose::Enrollment, 1).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn deny_attack_purpose() {
        assert_eq!(
            info_label(ExpandPurpose::LinkageAttack, 0),
            Err("purpose-mismatch")
        );
        assert_eq!(parse_purpose(""), Err("empty-purpose"));
    }
}
