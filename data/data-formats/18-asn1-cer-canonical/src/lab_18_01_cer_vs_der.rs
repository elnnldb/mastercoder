//! Lab 18-01 — CER vs DER length / form differences
//!
//! **WHY:** Both are canonical X.690 profiles; constructed length policy differs.
//! **WORKED EXAMPLE:** indefinite constructed → CER-ok / DER-reject.
//! **HARD MODE:** Rebuild classifier from the CER/DER table in LESSON.md.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Der,
    Cer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormVerdict {
    RequiredByDer,
    PreferredByCer,
    IllegalInBoth,
    AllowedTeachingBerOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodingChoice {
    pub constructed: bool,
    pub indefinite_length: bool,
    pub primitive_string: bool, // BIT/OCTET as single primitive
}

pub fn verdict(choice: EncodingChoice) -> FormVerdict {
    if choice.indefinite_length && !choice.constructed {
        return FormVerdict::IllegalInBoth;
    }
    if choice.indefinite_length && choice.constructed {
        // CER prefers indefinite for constructed; DER forbids
        return FormVerdict::PreferredByCer;
    }
    if choice.constructed && !choice.indefinite_length {
        // Definite constructed: required by DER; CER often still prefers indefinite
        return FormVerdict::RequiredByDer;
    }
    // Primitive definite
    if choice.primitive_string {
        return FormVerdict::RequiredByDer; // DER requires primitive strings; CER may fragment
    }
    FormVerdict::AllowedTeachingBerOnly
}

pub fn accepts(profile: Profile, choice: EncodingChoice) -> bool {
    match (profile, verdict(choice)) {
        (_, FormVerdict::IllegalInBoth) => false,
        (Profile::Der, FormVerdict::PreferredByCer) => false,
        (Profile::Der, FormVerdict::RequiredByDer) => true,
        (Profile::Cer, FormVerdict::PreferredByCer) => true,
        (Profile::Cer, FormVerdict::RequiredByDer) => {
            // CER can encode definite constructed, but preference is indefinite;
            // for strings, CER may use constructed fragments — primitive is still decodable.
            choice.constructed || choice.primitive_string
        }
        (_, FormVerdict::AllowedTeachingBerOnly) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indefinite_constructed_is_cer_not_der() {
        let c = EncodingChoice {
            constructed: true,
            indefinite_length: true,
            primitive_string: false,
        };
        assert_eq!(verdict(c), FormVerdict::PreferredByCer);
        assert!(accepts(Profile::Cer, c));
        assert!(!accepts(Profile::Der, c));
    }

    #[test]
    fn definite_constructed_required_by_der() {
        let c = EncodingChoice {
            constructed: true,
            indefinite_length: false,
            primitive_string: false,
        };
        assert_eq!(verdict(c), FormVerdict::RequiredByDer);
        assert!(accepts(Profile::Der, c));
    }

    #[test]
    fn indefinite_primitive_illegal() {
        let c = EncodingChoice {
            constructed: false,
            indefinite_length: true,
            primitive_string: true,
        };
        assert_eq!(verdict(c), FormVerdict::IllegalInBoth);
        assert!(!accepts(Profile::Der, c));
        assert!(!accepts(Profile::Cer, c));
    }
}
