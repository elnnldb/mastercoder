//! Lab 11-02 — leaky == demo guard
//!
//! **WHY:** Show the *dangerous* pattern and provide a linter-style guard that flags
//! use of `==` on digest-sized values in a toy AST of operations.
//!
//! **WORKED EXAMPLE:** classify compare ops as SAFE/UNSAFE.
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareKind {
    Safe,
    Unsafe,
}

pub fn classify_compare(op: &str, left_name: &str, right_name: &str) -> CompareKind {
    let digestish = ["mac", "tag", "digest", "hash", "sig", "token"];
    let names = [left_name.to_ascii_lowercase(), right_name.to_ascii_lowercase()];
    if op == "compare_digest" || op == "constant_time" {
        return CompareKind::Safe;
    }
    if op == "==" {
        if names
            .iter()
            .any(|n| digestish.iter().any(|d| n.contains(d)))
        {
            return CompareKind::Unsafe;
        }
        // default: prefer constant-time for secrets
        return CompareKind::Unsafe;
    }
    CompareKind::Unsafe
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_mac_eq() {
        assert_eq!(
            classify_compare("==", "mac_tag", "expected"),
            CompareKind::Unsafe
        );
    }

    #[test]
    fn allows_constant_time() {
        assert_eq!(
            classify_compare("constant_time", "tag", "expected"),
            CompareKind::Safe
        );
    }
}
