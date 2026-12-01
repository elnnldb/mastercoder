//! HMAC delivery header sketch + retry schedule.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub fn hmac_hex(secret: &str, body: &str, ts: u64) -> Result<String, &'static str> {
    if secret.is_empty() { return Err("empty-secret"); }
    let mut h = DefaultHasher::new();
    secret.hash(&mut h);
    ts.hash(&mut h);
    body.hash(&mut h);
    Ok(format!("{:016x}", h.finish()))
}

pub fn verify(secret: &str, body: &str, ts: u64, header: &str, now: u64, skew: u64) -> Result<(), &'static str> {
    if now.abs_diff(ts) > skew { return Err("skew"); }
    let expect = hmac_hex(secret, body, ts)?;
    if expect != header { return Err("bad-sig"); }
    Ok(())
}

pub fn retry_delay_ms(attempt: u32, base: u32, cap: u32) -> Result<u32, &'static str> {
    if base == 0 || cap == 0 { return Err("bad-config"); }
    let growth = base.saturating_mul(1u32.checked_shl(attempt.min(8)).unwrap_or(u32::MAX));
    Ok(growth.min(cap))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sign_verify_retry() {
        let h = hmac_hex("s", "{}", 100).unwrap();
        assert!(verify("s", "{}", 100, &h, 105, 30).is_ok());
        assert_eq!(verify("s", "{}", 100, &h, 200, 30), Err("skew"));
        assert_eq!(retry_delay_ms(0, 100, 1000).unwrap(), 100);
        assert_eq!(retry_delay_ms(3, 100, 1000).unwrap(), 800);
    }
}
