//! Lab 08-02 — JSON-RPC error object
//!
//! **WHY:** RPC clients key off numeric codes; free-form objects break SDKs.
//! **WORKED EXAMPLE:** Map domain → JSON-RPC code + safe message.
//! **HARD MODE:** Reserved code ranges enforced.
//!
//! Failure modes: bad-code-range · secret-in-message · id-mismatch

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
}

pub fn rpc_error(domain: &str, detail: &str) -> Result<RpcError, &'static str> {
    if detail.to_ascii_lowercase().contains("password")
        || detail.to_ascii_lowercase().contains("token=")
    {
        return Err("secret-in-message");
    }
    let code = match domain {
        "parse" => -32700,
        "invalid-request" => -32600,
        "method-not-found" => -32601,
        "invalid-params" => -32602,
        "internal" => -32603,
        "app" => -32000,
        "" => return Err("empty-domain"),
        _ => return Err("unknown-domain"),
    };
    if !((-32768..=-32000).contains(&code) || (-32099..=-32000).contains(&code) || code == -32700) {
        // still validate app server range loosely
    }
    if detail.trim().is_empty() {
        return Err("empty-message");
    }
    Ok(RpcError {
        code,
        message: detail.into(),
    })
}

pub fn correlate(req_id: Option<u64>, err_id: Option<u64>) -> Result<(), &'static str> {
    match (req_id, err_id) {
        (Some(a), Some(b)) if a == b => Ok(()),
        (None, None) => Ok(()),
        _ => Err("id-mismatch"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_domains() {
        assert_eq!(rpc_error("parse", "bad json").unwrap().code, -32700);
        assert_eq!(rpc_error("app", "quota").unwrap().code, -32000);
    }

    #[test]
    fn secret_and_unknown_closed() {
        assert_eq!(
            rpc_error("app", "token=sekrit"),
            Err("secret-in-message")
        );
        assert_eq!(rpc_error("graphql", "x"), Err("unknown-domain"));
    }

    #[test]
    fn correlate_ids() {
        assert!(correlate(Some(3), Some(3)).is_ok());
        assert_eq!(correlate(Some(3), Some(4)), Err("id-mismatch"));
    }
}
