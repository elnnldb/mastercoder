//! Lab 03-02 — Collect Results with early stop policy
//!
//! **WHY:** Batch jobs need fail-fast vs gather-all explicitly chosen.
//! **WORKED EXAMPLE:** Policy enum drives aggregation.
//! **HARD MODE:** Unknown policy fails closed.
//!
//! Failure modes: unknown-policy · empty-batch · silent-drop

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectPolicy {
    FailFast,
    GatherAll,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchReport {
    pub oks: Vec<u32>,
    pub errs: Vec<String>,
}

pub fn collect(items: &[Result<u32, &str>], policy: CollectPolicy) -> Result<BatchReport, &'static str> {
    if items.is_empty() {
        return Err("empty-batch");
    }
    let mut oks = Vec::new();
    let mut errs = Vec::new();
    for (i, it) in items.iter().enumerate() {
        match it {
            Ok(v) => oks.push(*v),
            Err(e) => {
                if e.is_empty() {
                    return Err("empty-error");
                }
                errs.push(format!("{i}:{e}"));
                if policy == CollectPolicy::FailFast {
                    break;
                }
            }
        }
    }
    Ok(BatchReport { oks, errs })
}

pub fn parse_policy(s: &str) -> Result<CollectPolicy, &'static str> {
    match s {
        "fail-fast" => Ok(CollectPolicy::FailFast),
        "gather-all" => Ok(CollectPolicy::GatherAll),
        "" => Err("empty-policy"),
        _ => Err("unknown-policy"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_fast_stops() {
        let items = [Ok(1), Err("boom"), Ok(3)];
        let r = collect(&items, CollectPolicy::FailFast).unwrap();
        assert_eq!(r.oks, vec![1]);
        assert_eq!(r.errs.len(), 1);
    }

    #[test]
    fn gather_all() {
        let items = [Ok(1), Err("a"), Err("b"), Ok(4)];
        let r = collect(&items, CollectPolicy::GatherAll).unwrap();
        assert_eq!(r.oks, vec![1, 4]);
        assert_eq!(r.errs.len(), 2);
    }

    #[test]
    fn policy_and_empty_closed() {
        assert_eq!(parse_policy("nope"), Err("unknown-policy"));
        assert_eq!(collect(&[], CollectPolicy::FailFast), Err("empty-batch"));
    }
}
