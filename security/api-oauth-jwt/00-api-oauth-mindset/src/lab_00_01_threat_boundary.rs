//! Lab 00-01 — OAuth / JWT / mTLS threat boundaries
//! Failure modes: oauth-as-crypto · jwt-as-session · mtls-as-authz · empty-purpose

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mechanism {
    Oauth,
    Jwt,
    Mtls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Delegation,
    ClaimsCarrier,
    ClientBind,
}

/// Map each mechanism to its intended security purpose.
pub fn allowed(mech: Mechanism, purpose: Purpose) -> Result<(), &'static str> {
    match (mech, purpose) {
        (Mechanism::Oauth, Purpose::Delegation) => Ok(()),
        (Mechanism::Jwt, Purpose::ClaimsCarrier) => Ok(()),
        (Mechanism::Mtls, Purpose::ClientBind) => Ok(()),
        (Mechanism::Oauth, Purpose::ClaimsCarrier) => Err("oauth-not-claims"),
        (Mechanism::Oauth, Purpose::ClientBind) => Err("oauth-not-bind"),
        (Mechanism::Jwt, Purpose::Delegation) => Err("jwt-not-delegation"),
        (Mechanism::Jwt, Purpose::ClientBind) => Err("jwt-as-session"),
        (Mechanism::Mtls, Purpose::Delegation) => Err("mtls-as-authz"),
        (Mechanism::Mtls, Purpose::ClaimsCarrier) => Err("mtls-not-claims"),
    }
}

pub fn parse_purpose(s: &str) -> Result<Purpose, &'static str> {
    match s.trim() {
        "delegation" | "authz" => Ok(Purpose::Delegation),
        "claims" | "bearer-claims" => Ok(Purpose::ClaimsCarrier),
        "bind" | "client-bind" => Ok(Purpose::ClientBind),
        "" => Err("empty-purpose"),
        _ => Err("unknown-purpose"),
    }
}

pub fn parse_mechanism(s: &str) -> Result<Mechanism, &'static str> {
    match s.trim().to_ascii_lowercase().as_str() {
        "oauth" | "oauth2" => Ok(Mechanism::Oauth),
        "jwt" | "jws" => Ok(Mechanism::Jwt),
        "mtls" | "m-tls" => Ok(Mechanism::Mtls),
        "" => Err("empty-mechanism"),
        _ => Err("unknown-mechanism"),
    }
}

/// Combined gate used by delivery suite: both sides must parse and match.
pub fn boundary_ok(mech: &str, purpose: &str) -> Result<(), &'static str> {
    let m = parse_mechanism(mech)?;
    let p = parse_purpose(purpose)?;
    allowed(m, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_boundaries() {
        assert!(allowed(Mechanism::Oauth, Purpose::Delegation).is_ok());
        assert!(allowed(Mechanism::Jwt, Purpose::ClaimsCarrier).is_ok());
        assert!(allowed(Mechanism::Mtls, Purpose::ClientBind).is_ok());
    }

    #[test]
    fn rejects_misuse() {
        assert_eq!(
            allowed(Mechanism::Jwt, Purpose::ClientBind),
            Err("jwt-as-session")
        );
        assert_eq!(
            allowed(Mechanism::Mtls, Purpose::Delegation),
            Err("mtls-as-authz")
        );
        assert_eq!(
            allowed(Mechanism::Oauth, Purpose::ClaimsCarrier),
            Err("oauth-not-claims")
        );
    }

    #[test]
    fn parse_and_combine() {
        assert_eq!(parse_purpose(""), Err("empty-purpose"));
        assert_eq!(parse_mechanism(""), Err("empty-mechanism"));
        assert!(boundary_ok("oauth", "delegation").is_ok());
        assert_eq!(boundary_ok("jwt", "bind"), Err("jwt-as-session"));
    }
}
