//! Lab 07-01 — toy RSA keygen (tiny primes)
//!
//! *** NOT FOR PRODUCTION ***
//! Uses tiny primes so tests are instant. Real RSA needs 2048+ bit moduli and
//! constant-time big-int libraries (use `ring` Ed25519 / RSA).
//!
//! **WHY:** See that n=pq, e, d with ed ≡ 1 (mod φ(n)).
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToyRsaKeyPair {
    pub n: u64,
    pub e: u64,
    pub d: u64,
    // NOT FOR PROD
}

fn egcd(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 {
        return (a, 1, 0);
    }
    let (g, x, y) = egcd(b, a % b);
    (g, y, x - (a / b) * y)
}

pub fn modinv(a: u64, m: u64) -> Result<u64, String> {
    let (g, x, _) = egcd((a % m) as i64, m as i64);
    if g != 1 {
        return Err("no inverse".into());
    }
    let x = x.rem_euclid(m as i64) as u64;
    Ok(x)
}

/// Teaching keygen with fixed tiny primes — NOT FOR PROD.
pub fn toy_rsa_keygen(p: u64, q: u64, e: u64) -> Result<ToyRsaKeyPair, String> {
    let n = p * q;
    let phi = (p - 1) * (q - 1);
    let d = modinv(e, phi)?;
    Ok(ToyRsaKeyPair { n, e, d })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_tiny_primes() {
        let kp = toy_rsa_keygen(61, 53, 17).unwrap();
        assert_eq!(kp.n, 3233);
        assert_eq!((kp.e * kp.d) % ((61 - 1) * (53 - 1)), 1);
    }
}
