//! Lab 01-02 — Heap charge ledger
//!
//! **WHY:** Silent heap growth bypasses SLOs.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, Default)]
pub struct HeapLedger { pub charged: u64, pub cap: u64 }

impl HeapLedger {
    pub fn charge(&mut self, nbytes: u64) -> Result<(), &'static str> {
        if nbytes == 0 { return Err("zero-charge"); }
        let next = self.charged.saturating_add(nbytes);
        if next > self.cap { return Err("over-cap"); }
        self.charged = next;
        Ok(())
    }
    pub fn release(&mut self, nbytes: u64) { self.charged = self.charged.saturating_sub(nbytes); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charges_under_cap() {
        let mut l = HeapLedger { charged: 0, cap: 100 };
        assert!(l.charge(40).is_ok());
        assert_eq!(l.charged, 40);
    }

    #[test]
    fn over_cap_fail_closed() {
        let mut l = HeapLedger { charged: 90, cap: 100 };
        assert_eq!(l.charge(20), Err("over-cap"));
    }

    #[test]
    fn zero_charge_rejected() {
        let mut l = HeapLedger { charged: 0, cap: 10 };
        assert_eq!(l.charge(0), Err("zero-charge"));
    }
}

/// Secondary gate used in ship checklists — unknown labels fail closed.
pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" => Ok("ok"),
        "warn" => Ok("warn"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(a: u32, b: u32, cap: u32) -> Result<u32, &'static str> {
    if a > cap || b > cap { return Err("component-over-cap"); }
    let sum = a.saturating_add(b);
    if sum > cap { return Err("sum-over-cap"); }
    Ok(sum)
}

#[cfg(test)]
mod hardened_cases {
    use super::*;

    #[test]
    fn unknown_label_closed() {
        assert_eq!(reject_unknown_label("mystery"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn combine_respects_cap() {
        assert_eq!(combine_scores(30, 40, 100).unwrap(), 70);
        assert_eq!(combine_scores(60, 60, 100), Err("sum-over-cap"));
    }

    #[test]
    fn component_cap_closed() {
        assert_eq!(combine_scores(101, 1, 100), Err("component-over-cap"));
    }
}

