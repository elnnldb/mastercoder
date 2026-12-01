//! Lab 00-01 — V2X crypto threat boundary
//! Failure modes: pki-only-fallacy · forge-scope · empty-purpose

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    AesCcm,
    Ecies,
    Ecdsa,
    ImplicitReconstruct,
    ButterflyExpand,
    Sm2,
    PkiValidate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    MessageSeal,
    MessageVerify,
    KeyExpand,
    CertPathValidate,
    ForgeSpdu,
}

pub fn allowed(control: Control, purpose: Purpose) -> Result<(), &'static str> {
    match (control, purpose) {
        (Control::AesCcm | Control::Ecies, Purpose::MessageSeal) => Ok(()),
        (Control::AesCcm | Control::Ecies | Control::Ecdsa | Control::Sm2, Purpose::MessageVerify) => {
            Ok(())
        }
        (Control::Ecdsa | Control::Sm2, Purpose::MessageSeal) => Ok(()), // sign == authenticity seal
        (Control::ButterflyExpand | Control::ImplicitReconstruct, Purpose::KeyExpand) => Ok(()),
        (Control::PkiValidate, Purpose::CertPathValidate) => Ok(()),
        (_, Purpose::ForgeSpdu) => Err("forge-scope"),
        (Control::PkiValidate, Purpose::MessageSeal | Purpose::MessageVerify) => {
            Err("pki-only-fallacy")
        }
        _ => Err("control-purpose-mismatch"),
    }
}

pub fn parse_purpose(s: &str) -> Result<Purpose, &'static str> {
    match s {
        "seal" => Ok(Purpose::MessageSeal),
        "verify" => Ok(Purpose::MessageVerify),
        "expand" => Ok(Purpose::KeyExpand),
        "pki" => Ok(Purpose::CertPathValidate),
        "forge" => Ok(Purpose::ForgeSpdu),
        "" => Err("empty-purpose"),
        _ => Err("unknown-purpose"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries() {
        assert!(allowed(Control::AesCcm, Purpose::MessageSeal).is_ok());
        assert_eq!(
            allowed(Control::PkiValidate, Purpose::MessageVerify),
            Err("pki-only-fallacy")
        );
        assert_eq!(allowed(Control::Ecdsa, Purpose::ForgeSpdu), Err("forge-scope"));
    }

    #[test]
    fn parse() {
        assert_eq!(parse_purpose("expand").unwrap(), Purpose::KeyExpand);
        assert_eq!(parse_purpose(""), Err("empty-purpose"));
    }
}
