//! Lab 09-01 — API OAuth delivery suite selector
//! Failure modes: partial-flags · suite-deny

#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub pkce_s256: bool,
    pub jwt_alg_allowlist: bool,
    pub mtls_bind: bool,
    pub owasp_gates: bool,
    pub sender_constrain: bool,
    pub ethics: bool,
}

pub fn gate(f: Flags) -> bool {
    f.pkce_s256
        && f.jwt_alg_allowlist
        && f.mtls_bind
        && f.owasp_gates
        && f.sender_constrain
        && f.ethics
}

pub fn missing(f: Flags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.pkce_s256 {
        m.push("pkce_s256");
    }
    if !f.jwt_alg_allowlist {
        m.push("jwt_alg_allowlist");
    }
    if !f.mtls_bind {
        m.push("mtls_bind");
    }
    if !f.owasp_gates {
        m.push("owasp_gates");
    }
    if !f.sender_constrain {
        m.push("sender_constrain");
    }
    if !f.ethics {
        m.push("ethics");
    }
    m
}

pub fn select_suite(name: &str) -> Result<Flags, &'static str> {
    match name {
        "full" => Ok(Flags {
            pkce_s256: true,
            jwt_alg_allowlist: true,
            mtls_bind: true,
            owasp_gates: true,
            sender_constrain: true,
            ethics: true,
        }),
        "jwt-only" => Ok(Flags {
            pkce_s256: false,
            jwt_alg_allowlist: true,
            mtls_bind: false,
            owasp_gates: false,
            sender_constrain: false,
            ethics: true,
        }),
        "pkce+jwt+mtls+owasp" => Ok(Flags {
            pkce_s256: true,
            jwt_alg_allowlist: true,
            mtls_bind: true,
            owasp_gates: true,
            sender_constrain: true,
            ethics: true,
        }),
        "" => Err("empty-suite"),
        _ => Err("unknown-suite"),
    }
}

pub fn ship_suite(name: &str) -> Result<(), &'static str> {
    let f = select_suite(name)?;
    if gate(f) {
        Ok(())
    } else {
        Err("suite-deny")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_on() {
        let f = Flags {
            pkce_s256: true,
            jwt_alg_allowlist: true,
            mtls_bind: true,
            owasp_gates: true,
            sender_constrain: true,
            ethics: true,
        };
        assert!(gate(f));
        assert!(missing(f).is_empty());
        assert!(ship_suite("full").is_ok());
        assert!(ship_suite("pkce+jwt+mtls+owasp").is_ok());
    }

    #[test]
    fn partial() {
        let f = Flags {
            pkce_s256: true,
            ..Flags::default()
        };
        assert!(!gate(f));
        assert!(missing(f).contains(&"jwt_alg_allowlist"));
        assert_eq!(ship_suite("jwt-only"), Err("suite-deny"));
        assert_eq!(ship_suite(""), Err("empty-suite"));
        assert_eq!(ship_suite("nope"), Err("unknown-suite"));
    }
}
