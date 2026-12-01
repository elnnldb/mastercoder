//! Lab 02-02 — Deterministic shuffle + min-train gate
//!
//! **WHY:** Reproducible splits need a seeded shuffle; empty inputs must fail closed.
//! **WORKED EXAMPLE:** Same seed → same order; train_bps < 5000 may fail majority gate.
//! **HARD MODE:** Wipe; rebuild seeded Fisher–Yates + split_indices.

use crate::lab_02_01_split_sum::{SplitErr, SplitRatios};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShuffleErr {
    Empty,
    Split(SplitErr),
}

/// Tiny LCG for deterministic, std-only shuffling (not crypto).
fn lcg_next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1);
    *state
}

pub fn shuffle_indices(n: usize, seed: u64) -> Result<Vec<usize>, ShuffleErr> {
    if n == 0 {
        return Err(ShuffleErr::Empty);
    }
    let mut idx: Vec<usize> = (0..n).collect();
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    for i in (1..n).rev() {
        let j = (lcg_next(&mut state) as usize) % (i + 1);
        idx.swap(i, j);
    }
    Ok(idx)
}

pub fn split_indices(
    n: usize,
    ratios: SplitRatios,
    seed: u64,
) -> Result<(Vec<usize>, Vec<usize>, Vec<usize>), ShuffleErr> {
    let order = shuffle_indices(n, seed)?;
    let (tr, va, te) = ratios.allocate(n).map_err(ShuffleErr::Split)?;
    let train = order[..tr].to_vec();
    let val = order[tr..tr + va].to_vec();
    let test = order[tr + va..tr + va + te].to_vec();
    Ok((train, val, test))
}

pub fn train_majority(train_bps: u32) -> bool {
    train_bps >= 5000
}

pub fn train_majority_f64(train: f64) -> bool {
    train >= 0.5
}

// Keep façade name used by earlier one-liner.
pub fn train_majority_legacy(train: f64) -> bool {
    train_majority_f64(train)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffle_deterministic_and_rejects_empty() {
        let a = shuffle_indices(8, 42).unwrap();
        let b = shuffle_indices(8, 42).unwrap();
        let c = shuffle_indices(8, 7).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 8);
        let mut sorted = a.clone();
        sorted.sort();
        assert_eq!(sorted, (0..8).collect::<Vec<_>>());
        assert_eq!(shuffle_indices(0, 1), Err(ShuffleErr::Empty));
    }

    #[test]
    fn split_indices_sizes() {
        let r = SplitRatios {
            train_bps: 6000,
            val_bps: 2000,
            test_bps: 2000,
        };
        let (tr, va, te) = split_indices(10, r, 99).unwrap();
        assert_eq!(tr.len() + va.len() + te.len(), 10);
        assert!(train_majority(r.train_bps));
        assert!(train_majority_f64(0.7));
        assert!(!train_majority(4000));
    }

    #[test]
    fn bad_ratios_surface() {
        let r = SplitRatios {
            train_bps: 5000,
            val_bps: 5000,
            test_bps: 1000,
        };
        assert!(matches!(
            split_indices(10, r, 1),
            Err(ShuffleErr::Split(SplitErr::SumMismatch))
        ));
    }
}
