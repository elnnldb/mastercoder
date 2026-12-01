//! Lab 16-01 — Executive counts
//!
//! **WHY:** Release reports need one-glance inventory / vuln / license / blocked counts.
//! **WORKED EXAMPLE:** Build ExecCounts from scan tallies.
//! **HARD MODE:** Wipe; rebuild ExecCounts + build_exec_counts.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecCounts {
    pub components: usize,
    pub vulnerabilities: usize,
    pub license_hits: usize,
    pub blocked: usize,
}

pub fn build_exec_counts(
    components: usize,
    vulnerabilities: usize,
    license_hits: usize,
    blocked: usize,
) -> ExecCounts {
    ExecCounts {
        components,
        vulnerabilities,
        license_hits,
        blocked,
    }
}

pub fn release_clear(c: &ExecCounts) -> bool {
    c.blocked == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_clear() {
        let c = build_exec_counts(40, 3, 1, 2);
        assert_eq!(c.components, 40);
        assert!(!release_clear(&c));
        assert!(release_clear(&build_exec_counts(10, 0, 0, 0)));
    }
}
