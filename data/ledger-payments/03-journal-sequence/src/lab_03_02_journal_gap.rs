//! Lab 03-02 — gap detection and duplicate rejection
//!
//! **WHY:** When ingesting a stream of journal seq numbers, gaps mean missing
//! entries (ops incident) and duplicates mean double-post risk.
//! **WORKED EXAMPLE:** `[1,2,3]` contiguous; `[1,2,4]` reports gap at 3;
//! `[1,2,2]` duplicate.
//! **HARD MODE:** Wipe; rebuild `scan_sequence`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapReport {
    Contiguous { last: u64 },
    Gap { missing: Vec<u64>, last_seen: u64 },
    Duplicate { seq: u64 },
    Empty,
    Unsorted { at_index: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanErr {
    ZeroInStream,
}

/// Scan an ordered stream of sequence numbers for gaps/duplicates.
pub fn scan_sequence(seqs: &[u64]) -> Result<GapReport, ScanErr> {
    if seqs.is_empty() {
        return Ok(GapReport::Empty);
    }
    if seqs.iter().any(|&s| s == 0) {
        return Err(ScanErr::ZeroInStream);
    }
    let mut missing = Vec::new();
    let mut prev = seqs[0];
    for (i, &cur) in seqs.iter().enumerate().skip(1) {
        if cur < prev {
            return Ok(GapReport::Unsorted { at_index: i });
        }
        if cur == prev {
            return Ok(GapReport::Duplicate { seq: cur });
        }
        if cur > prev + 1 {
            let mut m = prev + 1;
            while m < cur {
                missing.push(m);
                m += 1;
            }
        }
        prev = cur;
    }
    if missing.is_empty() {
        Ok(GapReport::Contiguous { last: prev })
    } else {
        Ok(GapReport::Gap {
            missing,
            last_seen: prev,
        })
    }
}

pub fn has_gap(seqs: &[u64]) -> bool {
    matches!(scan_sequence(seqs), Ok(GapReport::Gap { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contiguous_ok() {
        assert_eq!(
            scan_sequence(&[1, 2, 3, 4]).unwrap(),
            GapReport::Contiguous { last: 4 }
        );
        assert!(!has_gap(&[10, 11, 12]));
    }

    #[test]
    fn detects_gap_and_duplicate() {
        match scan_sequence(&[1, 2, 4, 5]).unwrap() {
            GapReport::Gap { missing, last_seen } => {
                assert_eq!(missing, vec![3]);
                assert_eq!(last_seen, 5);
            }
            other => panic!("expected gap, got {other:?}"),
        }
        assert!(matches!(
            scan_sequence(&[1, 2, 2, 3]).unwrap(),
            GapReport::Duplicate { seq: 2 }
        ));
        assert!(has_gap(&[1, 3]));
    }

    #[test]
    fn empty_and_unsorted() {
        assert_eq!(scan_sequence(&[]).unwrap(), GapReport::Empty);
        assert!(matches!(
            scan_sequence(&[3, 2, 1]).unwrap(),
            GapReport::Unsorted { at_index: 1 }
        ));
    }
}
