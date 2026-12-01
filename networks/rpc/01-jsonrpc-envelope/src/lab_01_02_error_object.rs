//! Lab 01-02 — JSON-RPC error object
//!
//! **WHY:** Clients branch on numeric codes; inventing codes breaks tooling.
//! **HARD MODE:** Wipe; rebuild standard code map.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
}

pub fn standard_error(name: &str) -> Option<JsonRpcError> {
    let (code, message) = match name {
        "parse" => (-32700, "Parse error"),
        "invalid_request" => (-32600, "Invalid Request"),
        "method_not_found" => (-32601, "Method not found"),
        "invalid_params" => (-32602, "Invalid params"),
        "internal" => (-32603, "Internal error"),
        _ => return None,
    };
    Some(JsonRpcError {
        code,
        message: message.into(),
    })
}

pub fn is_server_error(code: i32) -> bool {
    (-32099..=-32000).contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_not_found() {
        let e = standard_error("method_not_found").unwrap();
        assert_eq!(e.code, -32601);
    }

    #[test]
    fn server_error_range() {
        assert!(is_server_error(-32000));
        assert!(is_server_error(-32050));
        assert!(!is_server_error(-32601));
    }

    #[test]
    fn unknown_name_fail_closed() {
        assert!(standard_error("nope").is_none());
    }
}
