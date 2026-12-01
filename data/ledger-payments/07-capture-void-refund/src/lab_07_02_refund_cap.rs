//! Lab 07-02 — refund cap
pub fn refund_ok(captured: i64, already: i64, refund: i64) -> bool {
    refund > 0 && already + refund <= captured
}
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(refund_ok(100,20,30));} #[test] fn over(){assert!(!refund_ok(100,80,30));} }
