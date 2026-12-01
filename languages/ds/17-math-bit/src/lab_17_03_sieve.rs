//! Lab 17-03 — Sieve: primes <= n
//!
//! **Why this matters:** The Eratosthenes sieve is the baseline for prime generation,
//! factorization precomputation, and number-theory DP.
//!
//! **Worked example:** n=10 marks multiples of 2,3,5 → primes `[2,3,5,7]`.
//!
//! **Complexity:** `O(n log log n)` time, `O(n)` space for the table.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// All primes p with 2 <= p <= n; empty if n < 2.
pub fn primes_upto(n: usize) -> Vec<usize> {
    if n < 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p = 2usize;
    while p * p <= n {
        if is_prime[p] {
            let mut m = p * p;
            while m <= n {
                is_prime[m] = false;
                m += p;
            }
        }
        p += 1;
    }
    (2..=n).filter(|&i| is_prime[i]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sieve() {
        assert_eq!(primes_upto(1), Vec::<usize>::new());
        assert_eq!(primes_upto(10), vec![2, 3, 5, 7]);
        assert_eq!(primes_upto(30).len(), 10);
    }
}