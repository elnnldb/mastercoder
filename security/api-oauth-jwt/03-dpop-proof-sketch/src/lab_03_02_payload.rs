//! Lab 03-02 — DPoP JWT payload required fields + htm/htu bind
//! Failure modes: missing-jti · missing-htm · missing-htu · missing-iat · htu-mismatch · htm-mismatch · stale-iat

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DpopPayload {
    pub jti: String,
    pub htm: String,
    pub htu: String,
    pub iat: i64,
}

pub fn parse_dpop_payload(json: &str) -> Result<DpopPayload, &'static str> {
    if json.trim().is_empty() {
        return Err("empty-payload");
    }
    let v: Value = serde_json::from_str(json).map_err(|_| "bad-json")?;
    let obj = v.as_object().ok_or("not-object")?;

    let jti = obj
        .get("jti")
        .and_then(|x| x.as_str())
        .ok_or("missing-jti")?;
    if jti.is_empty() {
        return Err("empty-jti");
    }

    let htm = obj
        .get("htm")
        .and_then(|x| x.as_str())
        .ok_or("missing-htm")?;
    if htm.is_empty() {
        return Err("empty-htm");
    }

    let htu = obj
        .get("htu")
        .and_then(|x| x.as_str())
        .ok_or("missing-htu")?;
    if htu.is_empty() {
        return Err("empty-htu");
    }

    let iat = obj
        .get("iat")
        .and_then(|x| x.as_i64())
        .ok_or("missing-iat")?;

    Ok(DpopPayload {
        jti: jti.to_string(),
        htm: htm.to_string(),
        htu: htu.to_string(),
        iat,
    })
}

pub fn bind_request(
    proof: &DpopPayload,
    method: &str,
    url: &str,
    now: i64,
    max_age_secs: i64,
) -> Result<(), &'static str> {
    if method.is_empty() || url.is_empty() {
        return Err("empty-request");
    }
    if proof.htm != method {
        return Err("htm-mismatch");
    }
    if proof.htu != url {
        return Err("htu-mismatch");
    }
    if max_age_secs <= 0 {
        return Err("bad-max-age");
    }
    if now < proof.iat {
        return Err("iat-future");
    }
    if now - proof.iat > max_age_secs {
        return Err("stale-iat");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_and_binds() {
        let p = parse_dpop_payload(
            r#"{"jti":"abc","htm":"POST","htu":"https://rs.example/token","iat":1700000000}"#,
        )
        .unwrap();
        assert!(bind_request(
            &p,
            "POST",
            "https://rs.example/token",
            1700000010,
            60
        )
        .is_ok());
    }

    #[test]
    fn rejects_htu_htm_mismatch() {
        let p = parse_dpop_payload(
            r#"{"jti":"abc","htm":"POST","htu":"https://rs.example/token","iat":1700000000}"#,
        )
        .unwrap();
        assert_eq!(
            bind_request(&p, "GET", "https://rs.example/token", 1700000010, 60),
            Err("htm-mismatch")
        );
        assert_eq!(
            bind_request(
                &p,
                "POST",
                "https://rs.example/other",
                1700000010,
                60
            ),
            Err("htu-mismatch")
        );
    }

    #[test]
    fn rejects_missing_and_stale() {
        assert_eq!(
            parse_dpop_payload(r#"{"htm":"POST","htu":"https://x","iat":1}"#),
            Err("missing-jti")
        );
        assert_eq!(
            parse_dpop_payload(r#"{"jti":"a","htm":"POST","htu":"https://x"}"#),
            Err("missing-iat")
        );
        let p = parse_dpop_payload(
            r#"{"jti":"abc","htm":"POST","htu":"https://rs.example/token","iat":1700000000}"#,
        )
        .unwrap();
        assert_eq!(
            bind_request(&p, "POST", "https://rs.example/token", 1700001000, 60),
            Err("stale-iat")
        );
    }
}
