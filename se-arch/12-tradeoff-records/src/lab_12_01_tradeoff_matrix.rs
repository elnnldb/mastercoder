//! Lab 12-01 — Tradeoff matrix
//!
//! **WHY:** Architecture is multi-criteria. Score options against weighted axes.
//! **WORKED EXAMPLE:** latency/cost/complexity matrix for cache choices.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct OptionScore {
    pub name: String,
    pub scores: HashMap<String, f64>,
}

pub fn weighted_total(opt: &OptionScore, weights: &HashMap<&str, f64>) -> f64 {
    let mut total = 0.0;
    for (axis, w) in weights {
        total += *w * opt.scores.get(*axis).copied().unwrap_or(0.0);
    }
    total
}

pub fn rank(options: &[OptionScore], weights: &HashMap<&str, f64>) -> Vec<String> {
    let mut opts: Vec<_> = options.iter().collect();
    opts.sort_by(|a, b| weighted_total(b, weights).partial_cmp(&weighted_total(a, weights)).unwrap());
    opts.into_iter().map(|o| o.name.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_opts() {
        let weights = HashMap::from([("latency", 0.5), ("cost", 0.3), ("complexity", 0.2)]);
        let opts = vec![
            OptionScore {
                name: "redis".into(),
                scores: HashMap::from([("latency".into(), 9.0), ("cost".into(), 5.0), ("complexity".into(), 6.0)]),
            },
            OptionScore {
                name: "local".into(),
                scores: HashMap::from([("latency".into(), 10.0), ("cost".into(), 9.0), ("complexity".into(), 8.0)]),
            },
        ];
        assert_eq!(rank(&opts, &weights)[0], "local");
        assert!(weighted_total(&opts[1], &weights) > weighted_total(&opts[0], &weights));
    }
}
