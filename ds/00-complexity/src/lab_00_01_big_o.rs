//! Lab 00-01 — Big-O classification helpers
//!
//! **Why this matters:** Interviewers and reviewers judge code by asymptotic growth,
//! not constant factors. Recognizing whether a pattern is linear, quadratic, or logarithmic
//! tells you when an input size will blow up and which refactor buys the most relief.
//!
//! **Worked example:** Nested loops `for i in 0..n { for j in 0..n { ... } }` on n=1_000
//! touch about 1_000_000 body executions — classify as `O(n^2)`. Binary search on a sorted
//! slice of length 1_000_000 needs at most ~20 comparisons — `O(log n)`.
//!
//! **Complexity:** Classifiers are `O(1)`; `guess_class` is `O(k)` in sample count k.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Classify a loop that visits each of n elements once.
pub fn classify_linear_scan() -> &'static str {
    "O(n)"
}

/// Nested i in 0..n, j in 0..n → ?
pub fn classify_nested_n_n() -> &'static str {
    "O(n^2)"
}

/// Binary search on sorted slice length n.
pub fn classify_binary_search() -> &'static str {
    "O(log n)"
}

/// Merge sort style: T(n)=2T(n/2)+O(n).
pub fn classify_mergesort() -> &'static str {
    "O(n log n)"
}

/// Given ops counts for input sizes, guess the best-fitting class among
/// ["O(1)", "O(log n)", "O(n)", "O(n log n)", "O(n^2)"].
/// `samples` is pairs of (n, ops). Prefer the tightest that upper-bounds growth.
pub fn guess_class(samples: &[(u64, u64)]) -> &'static str {
    if samples.is_empty() {
        return "O(1)";
    }

    // For each candidate class, check whether ops grow like f(n) with a uniform constant
    // multiplier across all samples (relative error ≤ 25%).
    let classes: &[(&str, fn(u64) -> f64)] = &[
        ("O(1)", |_| 1.0),
        ("O(log n)", |n| (n as f64).log2().max(1.0)),
        ("O(n)", |n| n as f64),
        ("O(n log n)", |n| {
            if n <= 1 {
                1.0
            } else {
                n as f64 * (n as f64).log2()
            }
        }),
        ("O(n^2)", |n| (n as f64) * (n as f64)),
    ];

    for &(name, f) in classes {
        let mut ok = true;
        let mut ratio: Option<f64> = None;
        for &(n, ops) in samples {
            let expected = f(n);
            if expected <= 0.0 {
                ok = false;
                break;
            }
            let r = ops as f64 / expected;
            match ratio {
                None => ratio = Some(r),
                Some(base) => {
                    if base > 0.0 && (r - base).abs() / base > 0.25 {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if ok {
            return name;
        }
    }
    "O(n)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_classes() {
        assert_eq!(classify_linear_scan(), "O(n)");
        assert_eq!(classify_nested_n_n(), "O(n^2)");
        assert_eq!(classify_binary_search(), "O(log n)");
        assert_eq!(classify_mergesort(), "O(n log n)");
    }

    #[test]
    fn guess_from_samples() {
        // roughly n
        let linear = &[(10, 10), (100, 100), (1000, 1000)];
        assert_eq!(guess_class(linear), "O(n)");
        // roughly n^2
        let quad = &[(10, 100), (20, 400), (40, 1600)];
        assert_eq!(guess_class(quad), "O(n^2)");
    }
}