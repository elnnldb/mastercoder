//! Lab 16-02 — Correctness suite gate
//!
//! **WHY:** Ship only when correctness suite + optional bench floor pass.
//! **WORKED EXAMPLE:** Gate combines bool suite + throughput.
//! **HARD MODE:** Wipe; rebuild DeliveryGate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateReport {
    pub correctness_ok: bool,
    pub throughput_ok: bool,
}

impl GateReport {
    pub fn green(self) -> bool {
        self.correctness_ok && self.throughput_ok
    }
}

pub fn run_correctness_suite(cases: &[(bool,)]) -> bool {
    cases.iter().all(|(ok,)| *ok)
}

pub fn delivery_gate(correctness_ok: bool, throughput: f64, floor: f64) -> GateReport {
    GateReport {
        correctness_ok,
        throughput_ok: throughput >= floor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_required() {
        assert!(delivery_gate(true, 10.0, 5.0).green());
        assert!(!delivery_gate(false, 10.0, 5.0).green());
        assert!(!delivery_gate(true, 1.0, 5.0).green());
    }

    #[test]
    fn suite() {
        assert!(run_correctness_suite(&[(true,), (true,)]));
        assert!(!run_correctness_suite(&[(true,), (false,)]));
    }
}
