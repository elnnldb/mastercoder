//! Lab 14-02 — Refactor legacy API behind adapter (characterization)
//! Failure modes: behavior-drift · empty-input · unknown-op

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyOut { Ok(i32), Err(&'static str) }

pub fn legacy_compute(op: &str, a: i32, b: i32) -> LegacyOut {
    match op {
        "add" => LegacyOut::Ok(a.saturating_add(b)),
        "sub" => LegacyOut::Ok(a.saturating_sub(b)),
        "" => LegacyOut::Err("empty-input"),
        _ => LegacyOut::Err("unknown-op"),
    }
}

pub fn adapter_compute(op: &str, a: i32, b: i32) -> Result<i32, &'static str> {
    match legacy_compute(op, a, b) {
        LegacyOut::Ok(v) => Ok(v),
        LegacyOut::Err(e) => Err(e),
    }
}

pub fn characterize(cases: &[(&str, i32, i32)]) -> Result<Vec<i32>, &'static str> {
    if cases.is_empty() { return Err("empty-input"); }
    let mut out = Vec::new();
    for (op, a, b) in cases {
        out.push(adapter_compute(op, *a, *b)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_legacy() {
        assert_eq!(adapter_compute("add", 2, 3).unwrap(), 5);
        assert_eq!(characterize(&[("add", 1, 1), ("sub", 5, 2)]).unwrap(), vec![2, 3]);
        assert_eq!(adapter_compute("mul", 1, 1), Err("unknown-op"));
    }
}
