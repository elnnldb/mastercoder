//! Lab 11-02 — Severity band from vector metrics (educational sketch)
//!
//! **WHY:** Rough severity banding from parsed metrics — not a full CVSS calculator.
//! **WORKED EXAMPLE:** High confidentiality/integrity + network AV → Critical/High band.
//! **HARD MODE:** Wipe; rebuild banding heuristic from metrics map.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_11_01_cvss_vector_parse::{parse_cvss_vector, CvssVector};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeverityBand {
    Low,
    Medium,
    High,
    Critical,
}

pub fn band_from_vector(v: &CvssVector) -> SeverityBand {
    let conf = v.metrics.get("C").map(String::as_str).unwrap_or("N");
    let integ = v.metrics.get("I").map(String::as_str).unwrap_or("N");
    let avail = v.metrics.get("A").map(String::as_str).unwrap_or("N");
    let av = v.metrics.get("AV").map(String::as_str).unwrap_or("L");
    let impact_high = [conf, integ, avail].iter().filter(|&&x| x == "H").count();
    match (av, impact_high) {
        ("N", 3) => SeverityBand::Critical,
        ("N", 2) => SeverityBand::High,
        ("N", 1) => SeverityBand::Medium,
        (_, 2..=3) => SeverityBand::High,
        (_, 1) => SeverityBand::Medium,
        _ => SeverityBand::Low,
    }
}

pub fn band_from_str(s: &str) -> Result<SeverityBand, String> {
    Ok(band_from_vector(&parse_cvss_vector(s)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_high_ci() {
        let b = band_from_str("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:N").unwrap();
        assert_eq!(b, SeverityBand::High);
    }

    #[test]
    fn local_none_impact() {
        let b = band_from_str("CVSS:3.1/AV:L/AC:H/PR:H/UI:R/S:U/C:N/I:N/A:N").unwrap();
        assert_eq!(b, SeverityBand::Low);
    }
}
