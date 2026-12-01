//! Lab 09-01 — Gate pipeline
//!
//! **WHY:** Pipelines are ordered fail-closed stages. One red gate stops the train.
//! **WORKED EXAMPLE:** lint → test → security; short-circuit on first failure.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageResult {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

pub fn run_pipeline(stages: &[(&str, Box<dyn Fn() -> bool>)]) -> Vec<StageResult> {
    let mut results = Vec::new();
    for (name, fn_) in stages {
        let ok = fn_();
        results.push(StageResult {
            name: (*name).into(),
            ok,
            detail: if ok { "pass".into() } else { "fail".into() },
        });
        if !ok {
            break;
        }
    }
    results
}

pub fn pipeline_passed(results: &[StageResult]) -> bool {
    !results.is_empty() && results.iter().all(|r| r.ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn short_circuit() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let c1 = calls.clone();
        let c2 = calls.clone();
        let c3 = calls.clone();
        let stages: Vec<(&str, Box<dyn Fn() -> bool>)> = vec![
            ("lint", Box::new(move || { c1.borrow_mut().push("lint"); true })),
            ("test", Box::new(move || { c2.borrow_mut().push("test"); false })),
            ("sec", Box::new(move || { c3.borrow_mut().push("sec"); true })),
        ];
        let res = run_pipeline(&stages);
        assert_eq!(res.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["lint", "test"]);
        assert!(!pipeline_passed(&res));
        assert_eq!(*calls.borrow(), vec!["lint".to_string(), "test".to_string()]);
    }
}
