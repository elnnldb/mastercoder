//! Lab 09-02 — Compliance calc
//!
//! **WHY:** Compliance is whether measured SLI meets the target.
//! **WORKED EXAMPLE:** compliant(sli, target).
//! **HARD MODE:** Wipe; rebuild compliance helper.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compliance {
    Met,
    Breached,
}

pub fn compliance(sli: f64, target: f64) -> Compliance {
    if sli >= target {
        Compliance::Met
    } else {
        Compliance::Breached
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meets_target() {
        assert_eq!(compliance(0.9995, 0.999), Compliance::Met);
    }

    #[test]
    fn breaches() {
        assert_eq!(compliance(0.99, 0.999), Compliance::Breached);
    }
}
