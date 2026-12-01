//! Lab 07-02 — CVSS base score sketch
//!
//! **WHY:** Triage needs a deterministic educational score from base metrics.
//! **WORKED EXAMPLE:** Weighted sketch (NOT the official CVSS formula) for learning.
//! **HARD MODE:** Wipe; rebuild base_score_sketch from metrics map.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.
//!
//! NOTE: This is a teaching sketch — not FIRST.org official scoring math.

use crate::lab_07_01_vector_parse::CvssVector;

fn impact_weight(v: &str) -> f64 {
    match v {
        "H" => 0.56,
        "L" => 0.22,
        "N" => 0.0,
        _ => 0.0,
    }
}

/// Educational sketch score in 0.0..=10.0 from CIA + AV-ish weights.
pub fn base_score_sketch(v: &CvssVector) -> f64 {
    let c = v.metrics.get("C").map(|s| s.as_str()).unwrap_or("N");
    let i = v.metrics.get("I").map(|s| s.as_str()).unwrap_or("N");
    let a = v.metrics.get("A").map(|s| s.as_str()).unwrap_or("N");
    let iss = 1.0
        - ((1.0 - impact_weight(c)) * (1.0 - impact_weight(i)) * (1.0 - impact_weight(a)));
    let av = match v.metrics.get("AV").map(|s| s.as_str()).unwrap_or("N") {
        "N" => 0.85,
        "A" => 0.62,
        "L" => 0.55,
        "P" => 0.2,
        _ => 0.85,
    };
    let ac = match v.metrics.get("AC").map(|s| s.as_str()).unwrap_or("L") {
        "L" => 0.77,
        "H" => 0.44,
        _ => 0.77,
    };
    let raw = iss * av * ac * 10.0;
    (raw * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_07_01_vector_parse::parse_cvss_vector;

    #[test]
    fn high_impact_scores_above_medium() {
        let hi = parse_cvss_vector("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H").unwrap();
        let lo = parse_cvss_vector("CVSS:3.1/AV:L/AC:H/PR:H/UI:R/S:U/C:L/I:N/A:N").unwrap();
        assert!(base_score_sketch(&hi) > base_score_sketch(&lo));
        assert!(base_score_sketch(&hi) >= 5.0);
    }
}
