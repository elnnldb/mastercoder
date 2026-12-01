//! Lab 07-02 — Remaining OWASP API Top 10 style gates + combined suite
//! Failure modes: rate-limited · auth-missing · ssrf-blocked · misconfig · inventory · unsafe-consume · logging-gap

use crate::lab_07_01_bola_bfla::{gate_bfla, gate_bola, gate_mass_assignment};

/// API4 — Unrestricted resource consumption: rate-limit flag.
pub fn gate_rate_limit(rate_limited: bool) -> Result<(), &'static str> {
    if rate_limited {
        Err("rate-limited")
    } else {
        Ok(())
    }
}

/// API2 — Broken authentication: presence of validated auth marker.
pub fn gate_auth_present(auth_ok: bool) -> Result<(), &'static str> {
    if auth_ok {
        Ok(())
    } else {
        Err("auth-missing")
    }
}

/// API7 — SSRF: block non-allowlisted fetch targets.
pub fn gate_ssrf(url: &str, allow_hosts: &[&str]) -> Result<(), &'static str> {
    if url.is_empty() {
        return Err("empty-url");
    }
    if allow_hosts.is_empty() {
        return Err("empty-allowlist");
    }
    let host = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("");
    if allow_hosts.contains(&host) {
        Ok(())
    } else {
        Err("ssrf-blocked")
    }
}

/// API8 — Security misconfiguration flag.
pub fn gate_misconfig(secure_defaults: bool) -> Result<(), &'static str> {
    if secure_defaults {
        Ok(())
    } else {
        Err("misconfig")
    }
}

/// API9 — Improper inventory management: unknown endpoint.
pub fn gate_inventory(path: &str, known: &[&str]) -> Result<(), &'static str> {
    if path.is_empty() {
        return Err("empty-path");
    }
    if known.contains(&path) {
        Ok(())
    } else {
        Err("inventory")
    }
}

/// API10 — Unsafe consumption of APIs: untrusted upstream not attested.
pub fn gate_unsafe_consume(upstream_attested: bool) -> Result<(), &'static str> {
    if upstream_attested {
        Ok(())
    } else {
        Err("unsafe-consume")
    }
}

/// API3-ish logging/monitoring gap (teaching).
pub fn gate_logging(audit_on: bool) -> Result<(), &'static str> {
    if audit_on {
        Ok(())
    } else {
        Err("logging-gap")
    }
}

#[derive(Debug, Clone, Default)]
pub struct ApiGateInput<'a> {
    pub subject_id: &'a str,
    pub object_owner_id: &'a str,
    pub object_id: &'a str,
    pub role: &'a str,
    pub operation: &'a str,
    pub patch_fields: &'a [&'a str],
    pub rate_limited: bool,
    pub auth_ok: bool,
    pub fetch_url: &'a str,
    pub allow_hosts: &'a [&'a str],
    pub secure_defaults: bool,
    pub path: &'a str,
    pub known_paths: &'a [&'a str],
    pub upstream_attested: bool,
    pub audit_on: bool,
}

pub fn run_api_top10(input: &ApiGateInput<'_>) -> Result<(), &'static str> {
    gate_auth_present(input.auth_ok)?;
    gate_bola(input.subject_id, input.object_owner_id, input.object_id)?;
    gate_bfla(input.role, input.operation)?;
    gate_mass_assignment(input.patch_fields)?;
    gate_rate_limit(input.rate_limited)?;
    gate_ssrf(input.fetch_url, input.allow_hosts)?;
    gate_misconfig(input.secure_defaults)?;
    gate_inventory(input.path, input.known_paths)?;
    gate_unsafe_consume(input.upstream_attested)?;
    gate_logging(input.audit_on)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> ApiGateInput<'static> {
        ApiGateInput {
            subject_id: "u1",
            object_owner_id: "u1",
            object_id: "o1",
            role: "user",
            operation: "read",
            patch_fields: &["bio"],
            rate_limited: false,
            auth_ok: true,
            fetch_url: "https://cdn.example/x",
            allow_hosts: &["cdn.example"],
            secure_defaults: true,
            path: "/v1/items",
            known_paths: &["/v1/items"],
            upstream_attested: true,
            audit_on: true,
        }
    }

    #[test]
    fn suite_passes() {
        assert!(run_api_top10(&good()).is_ok());
    }

    #[test]
    fn suite_bola_and_rate() {
        let mut g = good();
        g.object_owner_id = "other";
        assert_eq!(run_api_top10(&g), Err("bola-object-mismatch"));
        let mut r = good();
        r.rate_limited = true;
        assert_eq!(run_api_top10(&r), Err("rate-limited"));
    }

    #[test]
    fn individual_gates() {
        assert_eq!(
            gate_ssrf("https://evil.internal/x", &["cdn.example"]),
            Err("ssrf-blocked")
        );
        assert_eq!(gate_inventory("/v0/secret", &["/v1/items"]), Err("inventory"));
        assert_eq!(gate_misconfig(false), Err("misconfig"));
        assert_eq!(gate_unsafe_consume(false), Err("unsafe-consume"));
        assert_eq!(gate_logging(false), Err("logging-gap"));
        assert_eq!(gate_auth_present(false), Err("auth-missing"));
    }
}
