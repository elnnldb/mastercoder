//! Lab 08-02 — Zone communication matrix
//!
//! **WHY:** Segmentation encodes who may talk to whom.
//! **WORKED EXAMPLE:** web→app allow; internet→data deny.
//! **HARD MODE:** Rebuild matrix lookup.
//! DEFENSIVE ONLY.

use std::collections::HashMap;

const ZONES: &[&str] = &["internet", "web", "app", "data"];

fn matrix() -> HashMap<(&'static str, &'static str), bool> {
    HashMap::from([
        (("internet", "web"), true),
        (("web", "app"), true),
        (("app", "data"), true),
        (("app", "app"), true),
    ])
}

pub fn allowed(src: &str, dst: &str) -> bool {
    if !ZONES.contains(&src) || !ZONES.contains(&dst) {
        return false;
    }
    let m = matrix();
    if src == dst && src != "internet" {
        return *m.get(&(src, dst)).unwrap_or(&true);
    }
    *m.get(&(src, dst)).unwrap_or(&false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert!(allowed("internet", "web"));
        assert!(allowed("web", "app"));
        assert!(!allowed("internet", "data"));
        assert!(!allowed("web", "data"));
    }
}
