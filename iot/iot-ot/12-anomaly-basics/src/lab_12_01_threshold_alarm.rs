//! Lab 12-01 — Threshold alarm with hysteresis
//!
//! **WHY:** Raw thresholds chatter — hysteresis prevents alarm flapping.
//! **WORKED EXAMPLE:** high 80 / clear 70; crosses up alarms; must drop below 70 to clear.
//! **HARD MODE:** Wipe; add deadband time; teach nuisance alarm fatigue.

pub struct HysteresisAlarm {
    pub high: f64,
    pub clear: f64,
    pub active: bool,
}

impl HysteresisAlarm {
    pub fn new(high: f64, clear: f64) -> Self {
        Self { high, clear, active: false }
    }
    pub fn update(&mut self, value: f64) -> bool {
        if !self.active && value >= self.high {
            self.active = true;
        } else if self.active && value <= self.clear {
            self.active = false;
        }
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hysteresis() {
        let mut a = HysteresisAlarm::new(80.0, 70.0);
        assert!(!a.update(79.0));
        assert!(a.update(80.0));
        assert!(a.update(75.0));
        assert!(!a.update(70.0));
    }
}

