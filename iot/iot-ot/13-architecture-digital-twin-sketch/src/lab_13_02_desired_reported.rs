//! Lab 13-02 — Desired vs reported convergence
//!
//! **WHY:** Desired/reported shadows drive convergence — delta is the control loop.
//! **WORKED EXAMPLE:** desired rpm 1000; reported 800 → pending delta.
//! **HARD MODE:** Wipe; add version conflict; teach eventual convergence.

use std::collections::HashMap;

#[derive(Default)]
pub struct Shadow {
    pub desired: HashMap<String, i32>,
    pub reported: HashMap<String, i32>,
}

impl Shadow {
    pub fn new() -> Self { Self::default() }
    pub fn set_desired(&mut self, fields: impl IntoIterator<Item = (String, i32)>) {
        self.desired.extend(fields);
    }
    pub fn set_reported(&mut self, fields: impl IntoIterator<Item = (String, i32)>) {
        self.reported.extend(fields);
    }
    pub fn pending(&self) -> HashMap<String, i32> {
        self.desired
            .iter()
            .filter(|(k, v)| self.reported.get(*k) != Some(*v))
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shadow() {
        let mut s = Shadow::new();
        s.set_desired([("rpm".into(), 1000)]);
        s.set_reported([("rpm".into(), 800)]);
        assert_eq!(s.pending().get("rpm"), Some(&1000));
        s.set_reported([("rpm".into(), 1000)]);
        assert!(s.pending().is_empty());
    }
}

