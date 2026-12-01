//! Lab 05-01 — JWT parts + alg allowlist
//!
//! **WHY:** Reject malformed JWTs and disallowed algs (including none) fail-closed.
//! **WORKED EXAMPLE:** Split three parts; parse `"alg"` from header JSON sketch; allowlist.
//! **HARD MODE:** Wipe; rebuild split + alg gate.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

pub fn split_jwt(token: &str) -> Result<[&str; 3], &'static str> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) {
        return Err("expected three non-empty segments");
    }
    Ok([parts[0], parts[1], parts[2]])
}

/// Tiny `"alg":"..."` extractor from a JSON object sketch (not a full parser).
pub fn parse_alg(header_json: &str) -> Result<&str, &'static str> {
    let key = "\"alg\"";
    let idx = header_json.find(key).ok_or("missing alg")?;
    let after = &header_json[idx + key.len()..];
    let after = after.trim_start().trim_start_matches(':').trim_start();
    let after = after.strip_prefix('"').ok_or("bad alg")?;
    let end = after.find('"').ok_or("bad alg")?;
    let alg = &after[..end];
    if alg.is_empty() {
        return Err("empty alg");
    }
    Ok(alg)
}

pub fn alg_allowed(alg: &str, allowlist: &[&str]) -> Result<(), &'static str> {
    if allowlist.iter().any(|a| *a == alg) {
        Ok(())
    } else {
        Err("alg_not_allowed")
    }
}

pub fn gate_structure_and_alg(
    token: &str,
    header_json: &str,
    allowlist: &[&str],
) -> Result<(), &'static str> {
    let _ = split_jwt(token)?;
    let alg = parse_alg(header_json)?;
    alg_allowed(alg, allowlist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_allowlists() {
        assert!(split_jwt("a.b.c").is_ok());
        assert!(split_jwt("a.b").is_err());
        assert_eq!(parse_alg(r#"{"alg":"HS256","typ":"JWT"}"#).unwrap(), "HS256");
        assert!(alg_allowed("HS256", &["HS256", "RS256"]).is_ok());
        assert!(alg_allowed("none", &["HS256", "RS256"]).is_err());
    }

    #[test]
    fn gate_ok() {
        assert!(gate_structure_and_alg(
            "hdr.pay.sig",
            r#"{"alg":"RS256"}"#,
            &["RS256"]
        )
        .is_ok());
    }
}
