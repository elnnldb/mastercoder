//! Lab 08-02 — SCT completeness gate
//!
//! **WHY:** Policy may require N SCTs from distinct logs.
//! **WORKED EXAMPLE:** Require at least min distinct log_ids.
//! **HARD MODE:** Wipe; rebuild completeness_ok alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SctRef {
    pub log_id: [u8; 8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CtPolicyError {
    TooFewLogs { have: usize, need: usize },
}

pub fn completeness_ok(scts: &[SctRef], min_distinct_logs: usize) -> Result<(), CtPolicyError> {
    let set: BTreeSet<_> = scts.iter().map(|s| s.log_id).collect();
    if set.len() < min_distinct_logs {
        Err(CtPolicyError::TooFewLogs {
            have: set.len(),
            need: min_distinct_logs,
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enough_logs() {
        let scts = vec![
            SctRef { log_id: [1; 8] },
            SctRef { log_id: [2; 8] },
        ];
        assert!(completeness_ok(&scts, 2).is_ok());
    }

    #[test]
    fn duplicate_logs_fail() {
        let scts = vec![
            SctRef { log_id: [1; 8] },
            SctRef { log_id: [1; 8] },
        ];
        assert_eq!(
            completeness_ok(&scts, 2),
            Err(CtPolicyError::TooFewLogs { have: 1, need: 2 })
        );
    }
}
