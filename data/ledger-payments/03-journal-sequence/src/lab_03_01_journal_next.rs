//! Lab 03-01 — monotonic journal sequence allocator
//!
//! **WHY:** Journal entry IDs must increase by exactly one. Gaps and rewinds
//! break auditability and make replay detection unreliable.
//! **WORKED EXAMPLE:** Fresh allocator yields 1, then 2, then 3. Attempting to
//! force a rewind via `observe` of a lower seq is rejected.
//! **HARD MODE:** Wipe; rebuild `JournalSeq::next` + `observe`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqErr {
    NotMonotonic { expected: u64, got: u64 },
    Overflow,
    ZeroForbidden,
}

#[derive(Debug, Clone)]
pub struct JournalSeq {
    next: u64,
}

impl JournalSeq {
    pub fn new() -> Self {
        Self { next: 1 }
    }

    pub fn from_last(last: u64) -> Result<Self, SeqErr> {
        if last == u64::MAX {
            return Err(SeqErr::Overflow);
        }
        Ok(Self { next: last + 1 })
    }

    pub fn peek(&self) -> u64 {
        self.next
    }

    /// Allocate the next sequence number (monotonic +1).
    pub fn next(&mut self) -> Result<u64, SeqErr> {
        let cur = self.next;
        if cur == 0 {
            return Err(SeqErr::ZeroForbidden);
        }
        self.next = cur.checked_add(1).ok_or(SeqErr::Overflow)?;
        Ok(cur)
    }

    /// Incorporate an externally observed seq; must equal `peek()`.
    pub fn observe(&mut self, seq: u64) -> Result<(), SeqErr> {
        if seq == 0 {
            return Err(SeqErr::ZeroForbidden);
        }
        if seq != self.next {
            return Err(SeqErr::NotMonotonic {
                expected: self.next,
                got: seq,
            });
        }
        self.next = seq.checked_add(1).ok_or(SeqErr::Overflow)?;
        Ok(())
    }
}

impl Default for JournalSeq {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_monotonic() {
        let mut s = JournalSeq::new();
        assert_eq!(s.next().unwrap(), 1);
        assert_eq!(s.next().unwrap(), 2);
        assert_eq!(s.next().unwrap(), 3);
        assert_eq!(s.peek(), 4);
    }

    #[test]
    fn observe_rejects_gap_and_duplicate() {
        let mut s = JournalSeq::from_last(5).unwrap();
        assert_eq!(s.peek(), 6);
        assert!(matches!(
            s.observe(7),
            Err(SeqErr::NotMonotonic {
                expected: 6,
                got: 7
            })
        ));
        s.observe(6).unwrap();
        assert!(matches!(
            s.observe(6),
            Err(SeqErr::NotMonotonic { .. })
        ));
    }

    #[test]
    fn rejects_zero() {
        let mut s = JournalSeq::new();
        assert!(matches!(s.observe(0), Err(SeqErr::ZeroForbidden)));
    }
}
