//! SLO / error-budget calculator sketch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compliance {
    Met,
    Breached,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Ok,
    Warning,
    Critical,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SloReport {
    pub sli: f64,
    pub target: f64,
    pub compliance: Compliance,
    pub burn: f64,
    pub severity: Severity,
}

pub fn availability_sli(success: u64, total: u64) -> Option<f64> {
    if total == 0 {
        None
    } else {
        Some(success as f64 / total as f64)
    }
}

pub fn compliance(sli: f64, target: f64) -> Compliance {
    if sli >= target {
        Compliance::Met
    } else {
        Compliance::Breached
    }
}

pub fn burn_rate(error_rate: f64, target: f64) -> Option<f64> {
    let budget = 1.0 - target;
    if budget <= 0.0 {
        None
    } else {
        Some(error_rate / budget)
    }
}

pub fn severity_from_burn(burn: f64) -> Severity {
    if burn >= 14.4 {
        Severity::Critical
    } else if burn >= 6.0 {
        Severity::Warning
    } else {
        Severity::Ok
    }
}

pub fn report(success: u64, total: u64, target: f64) -> Option<SloReport> {
    let sli = availability_sli(success, total)?;
    let error_rate = 1.0 - sli;
    let burn = burn_rate(error_rate, target)?;
    Some(SloReport {
        sli,
        target,
        compliance: compliance(sli, target),
        burn,
        severity: severity_from_burn(burn),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healthy_report() {
        let r = report(9990, 10000, 0.999).unwrap();
        assert_eq!(r.compliance, Compliance::Met);
        assert_eq!(r.severity, Severity::Ok);
    }

    #[test]
    fn fast_burn_critical() {
        // 10% errors vs 0.1% budget → burn 100
        let r = report(900, 1000, 0.999).unwrap();
        assert_eq!(r.compliance, Compliance::Breached);
        assert_eq!(r.severity, Severity::Critical);
        assert!(r.burn > 14.4);
    }
}
