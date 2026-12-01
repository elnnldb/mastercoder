//! Lab 09-02 — INTEGER RANGE → validation helpers
//!
//! **WHY:** INTEGER (0..255) should emit range checks / narrower host types when safe.
//! **WORKED EXAMPLE:** 0..255 → suggest u8 + `check_range`.
//! **HARD MODE:** Rebuild suggest_host_ty heuristics.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntRange {
    pub min: i64,
    pub max: i64,
}

pub fn suggest_rust_ty(r: IntRange) -> &'static str {
    if r.min >= 0 && r.max <= 255 {
        "u8"
    } else if r.min >= 0 && r.max <= 65535 {
        "u16"
    } else if r.min >= i32::MIN as i64 && r.max <= i32::MAX as i64 {
        "i32"
    } else {
        "i64"
    }
}

pub fn emit_range_check(name: &str, r: IntRange) -> String {
    format!(
        "pub fn check_{name}_range(v: i64) -> bool {{ v >= {} && v <= {} }}\n",
        r.min, r.max
    )
}

pub fn in_range(r: IntRange, v: i64) -> bool {
    v >= r.min && v <= r.max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_range() {
        let r = IntRange { min: 0, max: 255 };
        assert_eq!(suggest_rust_ty(r), "u8");
        assert!(in_range(r, 0));
        assert!(!in_range(r, -1));
        assert!(emit_range_check("age", r).contains("v >= 0 && v <= 255"));
    }

    #[test]
    fn wide_range() {
        let r = IntRange {
            min: -1_000_000_000_000,
            max: 1_000_000_000_000,
        };
        assert_eq!(suggest_rust_ty(r), "i64");
    }
}
