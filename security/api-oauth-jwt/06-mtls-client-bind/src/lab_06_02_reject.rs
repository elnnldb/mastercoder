//! Lab 06-02 — Reject SAN mismatch and expired certificate flag
//! Failure modes: san-mismatch · expired-cert · empty-expected · empty-presented

use crate::lab_06_01_bind::{bind_client, BindPolicy, ClientCertView};

pub fn reject_san_mismatch(expected_san: &str, presented_san: &str) -> Result<(), &'static str> {
    if expected_san.trim().is_empty() {
        return Err("empty-expected");
    }
    if presented_san.trim().is_empty() {
        return Err("empty-presented");
    }
    if expected_san != presented_san {
        return Err("san-mismatch");
    }
    Ok(())
}

pub fn reject_if_expired(expired: bool) -> Result<(), &'static str> {
    if expired {
        Err("expired-cert")
    } else {
        Ok(())
    }
}

/// Full gate: not expired AND SAN/CN bind OK.
pub fn mtls_client_gate(
    client_id: &str,
    cert: &ClientCertView,
    expected_identity: &str,
) -> Result<(), &'static str> {
    reject_if_expired(cert.expired)?;
    let policy = BindPolicy {
        expected_identity: expected_identity.to_string(),
        prefer_san: true,
    };
    bind_client(client_id, cert, &policy)?;
    if let Some(san) = cert.san_dns.first() {
        reject_san_mismatch(expected_identity, san)?;
    }
    Ok(())
}

pub fn san_list_contains(sans: &[String], needle: &str) -> Result<(), &'static str> {
    if needle.is_empty() {
        return Err("empty-presented");
    }
    if sans.is_empty() {
        return Err("empty-san-list");
    }
    if sans.iter().any(|s| s == needle) {
        Ok(())
    } else {
        Err("san-mismatch")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_expired() {
        assert_eq!(reject_if_expired(true), Err("expired-cert"));
        assert!(reject_if_expired(false).is_ok());
        let cert = ClientCertView {
            san_dns: vec!["app1.clients.example".into()],
            cn: None,
            expired: true,
        };
        assert_eq!(
            mtls_client_gate("app-1", &cert, "app1.clients.example"),
            Err("expired-cert")
        );
    }

    #[test]
    fn rejects_san_mismatch() {
        assert_eq!(
            reject_san_mismatch("a.example", "b.example"),
            Err("san-mismatch")
        );
        let cert = ClientCertView {
            san_dns: vec!["evil.example".into()],
            cn: None,
            expired: false,
        };
        assert_eq!(
            mtls_client_gate("app-1", &cert, "app1.clients.example"),
            Err("bind-mismatch")
        );
    }

    #[test]
    fn accepts_valid_and_list() {
        let cert = ClientCertView {
            san_dns: vec!["app1.clients.example".into(), "alt.example".into()],
            cn: Some("cn".into()),
            expired: false,
        };
        assert!(mtls_client_gate("app-1", &cert, "app1.clients.example").is_ok());
        assert!(san_list_contains(&cert.san_dns, "alt.example").is_ok());
        assert_eq!(
            san_list_contains(&cert.san_dns, "nope"),
            Err("san-mismatch")
        );
        assert_eq!(reject_san_mismatch("", "x"), Err("empty-expected"));
    }
}
