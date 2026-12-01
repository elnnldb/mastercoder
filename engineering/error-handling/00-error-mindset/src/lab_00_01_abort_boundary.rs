//! Lab 00-01 — Abort boundary table
//!
//! **WHY:** Mixing panic and Result without a boundary causes either silent
//! data loss or process death on expected faults.
//! **WORKED EXAMPLE:** Classify fault → Recoverable | Abort | ProgrammingBug.
//! **HARD MODE:** Wipe; rebuild the classifier from failure-mode comments.
//!
//! Failure modes: expected-fault-as-panic · bug-as-result · empty-reason

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultClass {
    Recoverable,
    Abort,
    ProgrammingBug,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaultEvent {
    pub kind: &'static str,
    pub expected: bool,
    pub corrupts_process: bool,
    pub reason: String,
}

pub fn classify(ev: &FaultEvent) -> Result<FaultClass, &'static str> {
    if ev.reason.trim().is_empty() {
        return Err("empty-reason");
    }
    if ev.kind.is_empty() {
        return Err("empty-kind");
    }
    if ev.corrupts_process {
        return Ok(FaultClass::Abort);
    }
    if !ev.expected {
        return Ok(FaultClass::ProgrammingBug);
    }
    Ok(FaultClass::Recoverable)
}

pub fn may_use_result(c: FaultClass) -> bool {
    matches!(c, FaultClass::Recoverable)
}

pub fn must_abort(c: FaultClass) -> bool {
    matches!(c, FaultClass::Abort)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_io_is_recoverable() {
        let ev = FaultEvent {
            kind: "io-timeout",
            expected: true,
            corrupts_process: false,
            reason: "peer stalled".into(),
        };
        assert_eq!(classify(&ev).unwrap(), FaultClass::Recoverable);
        assert!(may_use_result(FaultClass::Recoverable));
    }

    #[test]
    fn memory_corruption_aborts() {
        let ev = FaultEvent {
            kind: "heap-corrupt",
            expected: false,
            corrupts_process: true,
            reason: "allocator invariant broken".into(),
        };
        assert_eq!(classify(&ev).unwrap(), FaultClass::Abort);
        assert!(must_abort(FaultClass::Abort));
    }

    #[test]
    fn unexpected_logic_is_bug() {
        let ev = FaultEvent {
            kind: "invariant",
            expected: false,
            corrupts_process: false,
            reason: "queue len negative".into(),
        };
        assert_eq!(classify(&ev).unwrap(), FaultClass::ProgrammingBug);
    }

    #[test]
    fn empty_reason_closed() {
        let ev = FaultEvent {
            kind: "io",
            expected: true,
            corrupts_process: false,
            reason: "   ".into(),
        };
        assert_eq!(classify(&ev), Err("empty-reason"));
    }
}
