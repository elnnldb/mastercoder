//! Lab 17-02 — Fleet rollout waves
//!
//! **WHY:** Roll out firmware in waves — canaries before the herd.
//! **WORKED EXAMPLE:** 10 devices, 20% wave → 2 devices; advance expands.
//! **HARD MODE:** Wipe; add health abort; teach ring deployments.

use std::collections::HashSet;

pub struct FleetRollout {
    pub device_ids: Vec<String>,
    pub updated: HashSet<String>,
    pub wave: usize,
}

impl FleetRollout {
    pub fn new(device_ids: Vec<String>) -> Self {
        Self { device_ids, updated: HashSet::new(), wave: 0 }
    }
    pub fn next_wave(&mut self, fraction: f64) -> Vec<String> {
        let remaining: Vec<String> = self.device_ids.iter().filter(|d| !self.updated.contains(*d)).cloned().collect();
        let n = if remaining.is_empty() {
            0
        } else {
            ((self.device_ids.len() as f64) * fraction).max(1.0) as usize
        };
        let batch: Vec<String> = remaining.into_iter().take(n).collect();
        for d in &batch {
            self.updated.insert(d.clone());
        }
        self.wave += 1;
        batch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rollout() {
        let ids: Vec<_> = (0..10).map(|i| format!("d{i}")).collect();
        let mut r = FleetRollout::new(ids);
        let w1 = r.next_wave(0.2);
        assert_eq!(w1.len(), 2);
        let w2 = r.next_wave(0.2);
        assert_eq!(w2.len(), 2);
        assert!(w1.iter().all(|d| !w2.contains(d)));
    }
}

