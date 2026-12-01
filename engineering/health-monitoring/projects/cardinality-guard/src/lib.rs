//! Cardinality guard — label value + series caps.

use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub struct CardinalityGuard {
    pub max_values_per_label: usize,
    pub max_series: usize,
    label_values: HashMap<String, HashSet<String>>,
    series: HashSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admit {
    Ok,
    RejectLabelCap,
    RejectSeriesCap,
}

impl CardinalityGuard {
    pub fn new(max_values_per_label: usize, max_series: usize) -> Self {
        Self {
            max_values_per_label,
            max_series,
            label_values: HashMap::new(),
            series: HashSet::new(),
        }
    }

    pub fn admit(&mut self, series_key: &str, labels: &[(String, String)]) -> Admit {
        for (k, v) in labels {
            let set = self.label_values.entry(k.clone()).or_default();
            if !set.contains(v) {
                if set.len() >= self.max_values_per_label {
                    return Admit::RejectLabelCap;
                }
                set.insert(v.clone());
            }
        }
        if self.series.contains(series_key) {
            return Admit::Ok;
        }
        if self.series.len() >= self.max_series {
            return Admit::RejectSeriesCap;
        }
        self.series.insert(series_key.to_string());
        Admit::Ok
    }

    pub fn series_count(&self) -> usize {
        self.series.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_label_explosion() {
        let mut g = CardinalityGuard::new(2, 100);
        assert_eq!(
            g.admit("m{u=\"a\"}", &[("u".into(), "a".into())]),
            Admit::Ok
        );
        assert_eq!(
            g.admit("m{u=\"b\"}", &[("u".into(), "b".into())]),
            Admit::Ok
        );
        assert_eq!(
            g.admit("m{u=\"c\"}", &[("u".into(), "c".into())]),
            Admit::RejectLabelCap
        );
    }

    #[test]
    fn rejects_series_cap() {
        let mut g = CardinalityGuard::new(100, 1);
        assert_eq!(g.admit("a", &[]), Admit::Ok);
        assert_eq!(g.admit("b", &[]), Admit::RejectSeriesCap);
        assert_eq!(g.series_count(), 1);
    }
}
