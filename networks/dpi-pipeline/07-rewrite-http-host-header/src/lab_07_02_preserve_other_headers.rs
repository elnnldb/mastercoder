//! Lab 07-02 — Unmentioned headers preserved
//!
//! **WHY:** Rewrites must not drop unrelated fields.
//! **WORKED EXAMPLE:** User-Agent and path survive Host rewrite.
//! **HARD MODE:** Wipe; rebuild preservation check.
//! AUTHORIZED LAB ONLY.

use crate::lab_07_01_rewrite_host_copy::rewrite_host;

pub fn rewrite_preserving(request: &str, new_host: &str) -> String {
    rewrite_host(request, new_host).expect("host present")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_other_fields() {
        let orig =
            "GET /path HTTP/1.1\r\nHost: old\r\nUser-Agent: lab\r\nX-Trace: 1\r\n\r\n";
        let new = rewrite_preserving(orig, "new");
        assert!(new.contains("GET /path HTTP/1.1"));
        assert!(new.contains("User-Agent: lab"));
        assert!(new.contains("X-Trace: 1"));
        assert!(new.contains("Host: new"));
        assert!(!new.contains("Host: old"));
    }
}
