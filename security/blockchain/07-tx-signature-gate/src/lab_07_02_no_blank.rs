//! Lab 07-02 — reject blank / missing signatures (fail closed)
//!
//! **WHY:** Blank sig fields are a classic bypass when verifiers treat empty as
//! "skip". This gate refuses blank, whitespace-only, and all-zero tags before
//! any verify table lookup.
//! **WORKED EXAMPLE:** tag=`""` or `"000..0"` → BlankSig; non-blank proceeds to table.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlankErr {
    BlankSig,
    AllZeroSig,
    PayloadEmpty,
    VerifyFalse,
    MissingKey,
}

#[derive(Debug, Default, Clone)]
pub struct VerifyTable {
    /// key_id → expected tag for a given payload digest façade
    expected: HashMap<String, String>,
}

impl VerifyTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_expected(&mut self, key_id: impl Into<String>, tag: impl Into<String>) {
        self.expected.insert(key_id.into(), tag.into());
    }
}

pub fn reject_blank_sig(tag: &str) -> Result<(), BlankErr> {
    if tag.is_empty() || tag.chars().all(|c| c.is_whitespace()) {
        return Err(BlankErr::BlankSig);
    }
    let stripped = tag.trim();
    if !stripped.is_empty() && stripped.chars().all(|c| c == '0') {
        return Err(BlankErr::AllZeroSig);
    }
    Ok(())
}

/// Host façade: ed25519-like verify flag table. Still fail-closed on blank.
pub fn verify_with_table(
    table: &VerifyTable,
    key_id: &str,
    payload: &[u8],
    tag: &str,
) -> Result<(), BlankErr> {
    reject_blank_sig(tag)?;
    if payload.is_empty() {
        return Err(BlankErr::PayloadEmpty);
    }
    let expected = table.expected.get(key_id).ok_or(BlankErr::MissingKey)?;
    if expected == tag {
        Ok(())
    } else {
        Err(BlankErr::VerifyFalse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_blank_table_hit() {
        let mut t = VerifyTable::new();
        t.set_expected("alice", "deadbeef");
        verify_with_table(&t, "alice", b"hi", "deadbeef").unwrap();
        reject_blank_sig("abcd").unwrap();
    }

    #[test]
    fn blanks_and_zeros_and_misses_fail() {
        assert_eq!(reject_blank_sig(""), Err(BlankErr::BlankSig));
        assert_eq!(reject_blank_sig("   "), Err(BlankErr::BlankSig));
        assert_eq!(reject_blank_sig("0000"), Err(BlankErr::AllZeroSig));
        let mut t = VerifyTable::new();
        t.set_expected("alice", "deadbeef");
        assert_eq!(
            verify_with_table(&t, "alice", b"hi", ""),
            Err(BlankErr::BlankSig)
        );
        assert_eq!(
            verify_with_table(&t, "alice", b"hi", "cafebabe"),
            Err(BlankErr::VerifyFalse)
        );
        assert_eq!(
            verify_with_table(&t, "bob", b"hi", "deadbeef"),
            Err(BlankErr::MissingKey)
        );
        assert_eq!(
            verify_with_table(&t, "alice", b"", "deadbeef"),
            Err(BlankErr::PayloadEmpty)
        );
    }
}
