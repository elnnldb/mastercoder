//! Lab 14-01 — HIL device fake
//!
//! **WHY:** Hardware-in-loop fakes let firmware logic run without silicon — inject I/O.
//! **WORKED EXAMPLE:** set input; tick controller; observe output.
//! **HARD MODE:** Wipe; add timing jitter; teach contract tests vs HIL.

use std::collections::HashMap;

pub struct HilDevice {
    pub inputs: HashMap<String, bool>,
    pub outputs: HashMap<String, bool>,
}

impl Default for HilDevice {
    fn default() -> Self { Self::new() }
}

impl HilDevice {
    pub fn new() -> Self {
        Self {
            inputs: HashMap::from([("btn".into(), false)]),
            outputs: HashMap::from([("lamp".into(), false)]),
        }
    }
    pub fn set_input(&mut self, name: &str, value: bool) {
        self.inputs.insert(name.into(), value);
    }
    pub fn tick(&mut self) {
        let btn = *self.inputs.get("btn").unwrap_or(&false);
        self.outputs.insert("lamp".into(), btn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hil() {
        let mut d = HilDevice::new();
        d.set_input("btn", true);
        d.tick();
        assert_eq!(d.outputs.get("lamp"), Some(&true));
    }
}

