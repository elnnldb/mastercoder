//! Lab 07-02 — Require grpc-status trailer
//!
//! **WHY:** Missing trailers look like success at HTTP layer and hang clients.
//! **WORKED EXAMPLE:** Find grpc-status; parse i32; fail closed otherwise.
//! **HARD MODE:** Wipe; rebuild require_status_trailer + message lookup.
//! Host façade — trailer policy without h2.

pub fn require_status_trailer(trailers: &[(&str, &str)]) -> Result<i32, &'static str> {
    for (k, v) in trailers {
        if k.eq_ignore_ascii_case("grpc-status") {
            return v.parse().map_err(|_| "bad-status");
        }
    }
    Err("missing-grpc-status")
}

pub fn grpc_message<'a>(trailers: &[(&'a str, &'a str)]) -> Option<&'a str> {
    trailers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("grpc-message"))
        .map(|(_, v)| *v)
}

pub fn ok_call(trailers: &[(&str, &str)]) -> bool {
    matches!(require_status_trailer(trailers), Ok(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_status() {
        let t = [("grpc-status", "0"), ("grpc-message", "ok")];
        assert_eq!(require_status_trailer(&t), Ok(0));
        assert_eq!(grpc_message(&t), Some("ok"));
        assert!(ok_call(&t));
    }

    #[test]
    fn missing_or_bad() {
        assert_eq!(require_status_trailer(&[("content-type", "x")]), Err("missing-grpc-status"));
        assert_eq!(require_status_trailer(&[("grpc-status", "x")]), Err("bad-status"));
        assert!(!ok_call(&[("grpc-status", "14")]));
    }
}
