//! Lab 17-01 — GCD and modpow
//!
//! **Why this matters:** GCD/extended GCD underpin modular inverses and rational arithmetic;
//! binary exponentiation makes large powers under a modulus feasible.
//!
//! **Worked example:** `gcd(48,18)=6`; `mod_pow(2,10,1000)=24`.
//!
//! **Complexity:** GCD/egcd `O(log min(a,b))`; modpow `O(log exp)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// (base^exp) % modulus  (modulus > 1, exp >= 0)
pub fn mod_pow(base: u64, exp: u64, modulus: u64) -> u64 {
    if modulus == 1 {
        return 0;
    }
    let mut result = 1u64;
    let mut b = base % modulus;
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            result = (result * b) % modulus;
        }
        b = (b * b) % modulus;
        e >>= 1;
    }
    result
}

/// Extended gcd: returns (g, x, y) with ax + by = g = gcd(a,b)
pub fn egcd(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 {
        return (a, 1, 0);
    }
    let (g, x1, y1) = egcd(b, a % b);
    (g, y1, x1 - (a / b) * y1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nt() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(3, 0, 7), 1);
        let (g, x, y) = egcd(30, 20);
        assert_eq!(g, 10);
        assert_eq!(30 * x + 20 * y, 10);
    }
}