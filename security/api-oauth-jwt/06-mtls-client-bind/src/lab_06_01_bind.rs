//! Lab 06-01 — Bind client_id to certificate SAN / CN
//! Failure modes: empty-client · empty-identity · no-san-or-cn · bind-mismatch

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientCertView {
    pub san_dns: Vec<String>,
    pub cn: Option<String>,
    pub expired: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindPolicy {
    /// Expected DNS SAN or CN value for this client_id.
    pub expected_identity: String,
    /// Prefer SAN over CN when SAN is present.
    pub prefer_san: bool,
}

pub fn identity_from_cert(cert: &ClientCertView, prefer_san: bool) -> Result<String, &'static str> {
    if prefer_san {
        if let Some(san) = cert.san_dns.first() {
            if san.trim().is_empty() {
                return Err("empty-san");
            }
            return Ok(san.clone());
        }
    }
    if let Some(cn) = &cert.cn {
        if cn.trim().is_empty() {
            return Err("empty-cn");
        }
        return Ok(cn.clone());
    }
    if let Some(san) = cert.san_dns.first() {
        if san.trim().is_empty() {
            return Err("empty-san");
        }
        return Ok(san.clone());
    }
    Err("no-san-or-cn")
}

pub fn bind_client(
    client_id: &str,
    cert: &ClientCertView,
    policy: &BindPolicy,
) -> Result<(), &'static str> {
    if client_id.trim().is_empty() {
        return Err("empty-client");
    }
    if policy.expected_identity.trim().is_empty() {
        return Err("empty-identity");
    }
    let id = identity_from_cert(cert, policy.prefer_san)?;
    if id != policy.expected_identity {
        return Err("bind-mismatch");
    }
    // client_id registry check (teaching): identity string must equal registered value
    // In production this would be a DB lookup; here client_id labels the registration.
    if !client_id.is_empty() && policy.expected_identity != id {
        return Err("bind-mismatch");
    }
    Ok(())
}

pub fn register_expectation(client_id: &str, identity: &str) -> Result<BindPolicy, &'static str> {
    if client_id.is_empty() {
        return Err("empty-client");
    }
    if identity.is_empty() {
        return Err("empty-identity");
    }
    Ok(BindPolicy {
        expected_identity: identity.to_string(),
        prefer_san: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_san() {
        let cert = ClientCertView {
            san_dns: vec!["app1.clients.example".into()],
            cn: Some("ignored-cn".into()),
            expired: false,
        };
        let policy = register_expectation("app-1", "app1.clients.example").unwrap();
        assert!(bind_client("app-1", &cert, &policy).is_ok());
        assert_eq!(
            identity_from_cert(&cert, true).unwrap(),
            "app1.clients.example"
        );
    }

    #[test]
    fn falls_back_to_cn() {
        let cert = ClientCertView {
            san_dns: vec![],
            cn: Some("app2.clients.example".into()),
            expired: false,
        };
        let policy = BindPolicy {
            expected_identity: "app2.clients.example".into(),
            prefer_san: true,
        };
        assert!(bind_client("app-2", &cert, &policy).is_ok());
    }

    #[test]
    fn rejects_empty_and_mismatch() {
        let cert = ClientCertView {
            san_dns: vec!["other.example".into()],
            cn: None,
            expired: false,
        };
        let policy = register_expectation("app-1", "app1.clients.example").unwrap();
        assert_eq!(bind_client("app-1", &cert, &policy), Err("bind-mismatch"));
        assert_eq!(
            bind_client("", &cert, &policy),
            Err("empty-client")
        );
        assert_eq!(
            identity_from_cert(
                &ClientCertView {
                    san_dns: vec![],
                    cn: None,
                    expired: false
                },
                true
            ),
            Err("no-san-or-cn")
        );
    }
}
