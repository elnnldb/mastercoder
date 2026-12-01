//! Lab 03-01 — DPoP JWT header required fields
//! Failure modes: missing-typ · bad-typ · missing-alg · missing-jwk · empty-header

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DpopHeader {
    pub typ: String,
    pub alg: String,
}

pub fn parse_dpop_header(json: &str) -> Result<DpopHeader, &'static str> {
    if json.trim().is_empty() {
        return Err("empty-header");
    }
    let v: Value = serde_json::from_str(json).map_err(|_| "bad-json")?;
    let obj = v.as_object().ok_or("not-object")?;

    let typ = obj
        .get("typ")
        .and_then(|x| x.as_str())
        .ok_or("missing-typ")?;
    if typ != "dpop+jwt" {
        return Err("bad-typ");
    }

    let alg = obj
        .get("alg")
        .and_then(|x| x.as_str())
        .ok_or("missing-alg")?;
    if alg.is_empty() || alg == "none" {
        return Err("bad-alg");
    }

    let jwk = obj.get("jwk").ok_or("missing-jwk")?;
    if !jwk.is_object() {
        return Err("bad-jwk");
    }

    Ok(DpopHeader {
        typ: typ.to_string(),
        alg: alg.to_string(),
    })
}

pub fn require_typ_dpop(typ: &str) -> Result<(), &'static str> {
    if typ.is_empty() {
        return Err("missing-typ");
    }
    if typ != "dpop+jwt" {
        return Err("bad-typ");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_header() {
        let h = parse_dpop_header(
            r#"{"typ":"dpop+jwt","alg":"ES256","jwk":{"kty":"EC","crv":"P-256","x":"a","y":"b"}}"#,
        )
        .unwrap();
        assert_eq!(h.typ, "dpop+jwt");
        assert_eq!(h.alg, "ES256");
    }

    #[test]
    fn rejects_bad_typ_and_none() {
        assert_eq!(
            parse_dpop_header(r#"{"typ":"JWT","alg":"ES256","jwk":{}}"#),
            Err("bad-typ")
        );
        assert_eq!(
            parse_dpop_header(r#"{"typ":"dpop+jwt","alg":"none","jwk":{}}"#),
            Err("bad-alg")
        );
        assert_eq!(
            parse_dpop_header(r#"{"typ":"dpop+jwt","alg":"ES256"}"#),
            Err("missing-jwk")
        );
    }

    #[test]
    fn rejects_empty_and_missing() {
        assert_eq!(parse_dpop_header(""), Err("empty-header"));
        assert_eq!(
            parse_dpop_header(r#"{"alg":"ES256","jwk":{}}"#),
            Err("missing-typ")
        );
        assert_eq!(require_typ_dpop("dpop+jwt"), Ok(()));
        assert_eq!(require_typ_dpop("JWT"), Err("bad-typ"));
    }
}
