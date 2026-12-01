//! Lab 02-01 — Layer cache key invalidation
//! Failure modes: empty-parent · checksum-change · instr-mismatch

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerKey { pub parent: String, pub instr: String, pub payload_sum: u64 }

pub fn cache_key(parent: &str, instr: &str, payload: &str) -> Result<LayerKey, &'static str> {
    if parent.is_empty() { return Err("empty-parent"); }
    if instr.is_empty() { return Err("empty-instr"); }
    let mut sum = 0u64;
    for b in payload.as_bytes() { sum = sum.wrapping_mul(16777619) ^ (*b as u64); }
    Ok(LayerKey { parent: parent.into(), instr: instr.into(), payload_sum: sum })
}

pub fn hit(cached: &LayerKey, parent: &str, instr: &str, payload: &str) -> Result<bool, &'static str> {
    let k = cache_key(parent, instr, payload)?;
    Ok(k == *cached)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit_miss() {
        let k = cache_key("base", "COPY", "a.txt").unwrap();
        assert!(hit(&k, "base", "COPY", "a.txt").unwrap());
        assert!(!hit(&k, "base", "COPY", "b.txt").unwrap());
        assert_eq!(cache_key("", "RUN", "x"), Err("empty-parent"));
    }
}
