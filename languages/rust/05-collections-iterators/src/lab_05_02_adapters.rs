//! Lab 05-02 — Iterator adapters
//!
//! # Learn the hard way
//!
//! Adapters are lazy — nothing runs until a consumer (`sum`, `collect`).
//! Chains express pipelines; prefer them over index soup when clarity wins.

pub fn sum_squares_of_evens(xs: &[i32]) -> i32 {
    xs.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}

pub fn flat_words(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.split_whitespace())
        .map(|w| w.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_sq() {
        assert_eq!(sum_squares_of_evens(&[1, 2, 3, 4]), 4 + 16);
    }

    #[test]
    fn flat() {
        assert_eq!(flat_words(&["a b", "c"]), vec!["a", "b", "c"]);
    }
}
