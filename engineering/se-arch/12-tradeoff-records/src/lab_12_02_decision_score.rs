//! Lab 12-02 — Decision score record
//!
//! **WHY:** Record *why* you picked option A — not just the winner.
//! **WORKED EXAMPLE:** DecisionRecord with rejected alternatives + risks.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone)]
pub struct DecisionRecord {
    pub title: String,
    pub chosen: String,
    pub score: f64,
    pub rejected: Vec<String>,
    pub risks: Vec<String>,
    pub revisit_when: String,
}

impl DecisionRecord {
    pub fn summary(&self) -> String {
        let rej = if self.rejected.is_empty() {
            "none".to_string()
        } else {
            self.rejected.join(", ")
        };
        format!(
            "{}: chose {} (score={:.1}); rejected {}",
            self.title, self.chosen, self.score, rej
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary() {
        let d = DecisionRecord {
            title: "Cache".into(),
            chosen: "local".into(),
            score: 8.5,
            rejected: vec!["redis".into()],
            risks: vec!["multi-instance skew".into()],
            revisit_when: "multi-region".into(),
        };
        let s = d.summary();
        assert!(s.contains("local") && s.contains("redis"));
    }
}
