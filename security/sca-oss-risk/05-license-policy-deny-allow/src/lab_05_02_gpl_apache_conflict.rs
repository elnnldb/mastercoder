//! Lab 05-02 — GPL vs Apache conflict
//!
//! **WHY:** Classic compliance sketch: copyleft + permissive outbound asymmetry.
//! **WORKED EXAMPLE:** GPL-3.0-only paired with Apache-2.0 → Conflict in this matrix.
//! **HARD MODE:** Wipe; rebuild Compat + license_pair_compat.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: teaching matrix only — not legal advice.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compat {
    Compatible,
    Conflict,
    Unknown,
}

pub fn license_pair_compat(a: &str, b: &str) -> Compat {
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() || b.is_empty() {
        return Compat::Unknown;
    }
    if a == b {
        return Compat::Compatible;
    }
    let gplish = |x: &str| x.starts_with("GPL-3.0");
    match (a, b) {
        ("MIT", "Apache-2.0") | ("Apache-2.0", "MIT") => Compat::Compatible,
        (x, "Apache-2.0") | ("Apache-2.0", x) if gplish(x) => Compat::Conflict,
        (x, "MIT") | ("MIT", x) if gplish(x) => Compat::Conflict, // sketch: copyleft vs permissive outbound
        _ => Compat::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mit_apache_ok_gpl_conflicts() {
        assert_eq!(license_pair_compat("MIT", "Apache-2.0"), Compat::Compatible);
        assert_eq!(
            license_pair_compat("GPL-3.0-only", "Apache-2.0"),
            Compat::Conflict
        );
    }
}
