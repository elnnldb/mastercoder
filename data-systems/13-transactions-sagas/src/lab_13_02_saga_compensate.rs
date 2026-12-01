//! Lab 13-02 — Saga with compensation
//!
//! **WHY:** Sagas chain local txns with compensations — forward progress or undo.
//! **WORKED EXAMPLE:** step2 fails → compensate step1.
//! **HARD MODE:** Wipe; add timeout/retry; teach orchestration vs choreography.

pub struct Saga {
    pub log: Vec<String>,
    undos: Vec<Box<dyn FnMut(&mut Vec<String>)>>,
}

impl Default for Saga {
    fn default() -> Self { Self::new() }
}

impl Saga {
    pub fn new() -> Self { Self { log: Vec::new(), undos: Vec::new() } }
    pub fn run_step<A, C>(&mut self, name: &str, action: A, compensate: C)
    where
        A: FnOnce(),
        C: FnMut() + 'static,
    {
        action();
        self.log.push(format!("do:{name}"));
        let name = name.to_string();
        let mut compensate = compensate;
        self.undos.push(Box::new(move |log| {
            compensate();
            log.push(format!("undo:{name}"));
        }));
    }
    pub fn compensate_all(&mut self) {
        while let Some(mut undo) = self.undos.pop() {
            undo(&mut self.log);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn saga() {
        let mut s = Saga::new();
        let state = Rc::new(RefCell::new(std::collections::HashMap::from([("a", 0), ("b", 0)])));
        let st = state.clone();
        s.run_step("reserve", || { st.borrow_mut().insert("a", 1); }, {
            let st = state.clone();
            move || { st.borrow_mut().insert("a", 0); }
        });
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            s.run_step("charge", || panic!("pay fail"), || {});
        }));
        assert!(failed.is_err());
        s.compensate_all();
        assert_eq!(state.borrow()["a"], 0);
        assert_eq!(s.log, vec!["do:reserve".to_string(), "undo:reserve".to_string()]);
    }
}

