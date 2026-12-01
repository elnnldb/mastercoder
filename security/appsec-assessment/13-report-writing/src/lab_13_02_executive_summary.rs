//! Lab 13-02 — Executive summary fields
//!
//! **WHY:** Executives need risk posture, top issues, and remediation ask — not raw dumps.
//! **WORKED EXAMPLE:** derive ExecSummary from report counts + top findings.
//! **HARD MODE:** Wipe; rebuild exec summary derivation.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_13_01_report_builder::Report;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecSummary {
    pub engagement: String,
    pub overall_risk: String,
    pub total_findings: usize,
    pub high_or_critical: usize,
    pub top_titles: Vec<String>,
    pub ask: String,
}

pub fn overall_risk(high_or_critical: usize) -> &'static str {
    match high_or_critical {
        0 => "Low",
        1..=2 => "Medium",
        3..=5 => "High",
        _ => "Critical",
    }
}

pub fn exec_summary(report: &Report) -> ExecSummary {
    let high_or_critical = report.count_by_severity("High") + report.count_by_severity("Critical");
    let mut tops: Vec<(String, String)> = report
        .findings
        .iter()
        .map(|f| (f.severity.clone(), f.title.clone()))
        .collect();
    tops.sort_by(|a, b| severity_rank(&b.0).cmp(&severity_rank(&a.0)));
    let top_titles: Vec<String> = tops.into_iter().take(3).map(|(_, t)| t).collect();
    ExecSummary {
        engagement: report.engagement.clone(),
        overall_risk: overall_risk(high_or_critical).into(),
        total_findings: report.findings.len(),
        high_or_critical,
        top_titles,
        ask: "Remediate High/Critical within SLA; schedule retest".into(),
    }
}

fn severity_rank(s: &str) -> u8 {
    match s {
        "Critical" => 4,
        "High" => 3,
        "Medium" => 2,
        "Low" => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::super::lab_13_01_report_builder::{FindingSummary, Report};
    use super::*;

    #[test]
    fn derives_medium_risk() {
        let mut r = Report::new("Acme Q1", "api");
        r.add_finding(FindingSummary {
            id: "F-1".into(),
            title: "Authz gap".into(),
            severity: "High".into(),
        });
        r.add_finding(FindingSummary {
            id: "F-2".into(),
            title: "Missing CSP".into(),
            severity: "Medium".into(),
        });
        let e = exec_summary(&r);
        assert_eq!(e.overall_risk, "Medium");
        assert_eq!(e.high_or_critical, 1);
        assert_eq!(e.top_titles[0], "Authz gap");
    }
}
