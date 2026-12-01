//! Lab 07-02 — Binary search on answer: koko eating bananas
//!
//! **Why this matters:** When feasibility is monotone in a parameter (speed, capacity, time),
//! binary search the answer space instead of enumerating — classic "minimize maximum" pattern.
//!
//! **Worked example:** piles `[3,6,7,11]`, h=8 — speed 4 needs 1+2+2+3=8 hours (feasible); speed 3 needs 10 → min speed 4.
//!
//! **Complexity:** `O(n log M)` with M = max pile; `O(1)` extra space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Min eating speed to finish `piles` in `h` hours (ceil division per pile).
pub fn min_eating_speed(piles: &[i32], h: i32) -> i32 {
    fn hours(piles: &[i32], speed: i64) -> i64 {
        piles
            .iter()
            .map(|&p| (p as i64 + speed - 1) / speed)
            .sum()
    }
    let mut lo = 1i64;
    let mut hi = *piles.iter().max().unwrap_or(&1) as i64;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if hours(piles, mid) <= h as i64 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koko() {
        assert_eq!(min_eating_speed(&[3, 6, 7, 11], 8), 4);
        assert_eq!(min_eating_speed(&[30, 11, 23, 4, 20], 5), 30);
        assert_eq!(min_eating_speed(&[30, 11, 23, 4, 20], 6), 23);
    }
}