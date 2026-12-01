//! Lab 00-02 — ethics deny list for V2X crypto labs

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    SealWithAesCcm,
    VerifyEcdsa,
    ReconstructImplicit,
    ExpandButterfly,
    DeanonymizePse,
    ForgeSignedBsm,
    ExtractCaPrivate,
}

pub fn ethics_allow(req: Request) -> Result<(), &'static str> {
    match req {
        Request::SealWithAesCcm
        | Request::VerifyEcdsa
        | Request::ReconstructImplicit
        | Request::ExpandButterfly => Ok(()),
        Request::DeanonymizePse => Err("ethics-deanonymize"),
        Request::ForgeSignedBsm => Err("ethics-forge"),
        Request::ExtractCaPrivate => Err("ethics-ca-extract"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_defensive() {
        assert!(ethics_allow(Request::VerifyEcdsa).is_ok());
        assert!(ethics_allow(Request::ReconstructImplicit).is_ok());
    }

    #[test]
    fn deny_attacks() {
        assert_eq!(ethics_allow(Request::ForgeSignedBsm), Err("ethics-forge"));
        assert_eq!(ethics_allow(Request::DeanonymizePse), Err("ethics-deanonymize"));
        assert_eq!(ethics_allow(Request::ExtractCaPrivate), Err("ethics-ca-extract"));
    }
}
