//! Lab 18-02 — Sidecar timeout budget split
//! Failure modes: zero-budget · over-alloc · empty-hop

#[derive(Debug, Clone)]
#[derive(PartialEq, Eq)]
pub struct HopBudget { pub name: String, pub ms: u64 }

pub fn allocate(total_ms: u64, hops: &[(&str, u64)]) -> Result<Vec<HopBudget>, &'static str> {
    if total_ms == 0 { return Err("zero-budget"); }
    if hops.is_empty() { return Err("empty-hop"); }
    let mut out = Vec::new();
    let mut sum = 0u64;
    for (name, ms) in hops {
        if name.is_empty() { return Err("empty-hop"); }
        if *ms == 0 { return Err("zero-budget"); }
        sum = sum.saturating_add(*ms);
        out.push(HopBudget { name: (*name).into(), ms: *ms });
    }
    if sum > total_ms { return Err("over-alloc"); }
    Ok(out)
}

pub fn remaining(total_ms: u64, used_ms: u64) -> Result<u64, &'static str> {
    if used_ms > total_ms { return Err("over-alloc"); }
    Ok(total_ms - used_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budgets() {
        let hops = allocate(300, &[("auth", 50), ("upstream", 200)]).unwrap();
        assert_eq!(hops.len(), 2);
        assert_eq!(allocate(100, &[("a", 80), ("b", 40)]), Err("over-alloc"));
        assert_eq!(remaining(300, 50).unwrap(), 250);
    }
}
