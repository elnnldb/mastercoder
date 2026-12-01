//! Lab 06-02 — otpauth URI parse (provisioning)
//! Failure modes: bad-scheme · missing-secret · bad-digits

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtpAuth {
    pub kind: String, // hotp|totp
    pub label: String,
    pub secret_b32: String,
    pub digits: u32,
    pub period: Option<u64>,
    pub counter: Option<u64>,
}

pub fn parse_otpauth(uri: &str) -> Result<OtpAuth, &'static str> {
    let rest = uri.strip_prefix("otpauth://").ok_or("bad-scheme")?;
    let (kind, rest) = rest.split_once('/').ok_or("bad-path")?;
    if kind != "hotp" && kind != "totp" { return Err("bad-kind"); }
    let (label, query) = rest.split_once('?').ok_or("missing-query")?;
    if label.is_empty() { return Err("empty-label"); }
    let mut secret = None;
    let mut digits = 6u32;
    let mut period = None;
    let mut counter = None;
    for part in query.split('&') {
        let (k, v) = part.split_once('=').ok_or("bad-query")?;
        match k {
            "secret" => secret = Some(v.to_string()),
            "digits" => {
                digits = v.parse().map_err(|_| "bad-digits")?;
                if !(6..=8).contains(&digits) { return Err("bad-digits"); }
            }
            "period" => period = Some(v.parse().map_err(|_| "bad-period")?),
            "counter" => counter = Some(v.parse().map_err(|_| "bad-counter")?),
            _ => {}
        }
    }
    let secret_b32 = secret.ok_or("missing-secret")?;
    if secret_b32.is_empty() { return Err("missing-secret"); }
    if kind == "totp" && period == Some(0) { return Err("bad-period"); }
    Ok(OtpAuth { kind: kind.into(), label: label.into(), secret_b32, digits, period, counter })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_totp() {
        let u = "otpauth://totp/Acme:user@ex?secret=JBSWY3DPEHPK3PXP&digits=6&period=30";
        let p = parse_otpauth(u).unwrap();
        assert_eq!(p.kind, "totp");
        assert_eq!(p.period, Some(30));
    }
    #[test]
    fn rejects() {
        assert_eq!(parse_otpauth("https://x"), Err("bad-scheme"));
        assert_eq!(parse_otpauth("otpauth://totp/L?digits=6"), Err("missing-secret"));
    }
}
