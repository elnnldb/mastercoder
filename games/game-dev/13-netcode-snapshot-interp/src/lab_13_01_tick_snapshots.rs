//! Lab 13-01 — Tick snapshots
//!
//! **WHY:** Netcode stores per-tick world snapshots for interpolation.
//! **WORKED EXAMPLE:** Ring of snapshots keyed by tick.
//! **HARD MODE:** Wipe; rebuild snapshot buffer.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapshot {
    pub tick: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Default)]
pub struct SnapshotBuffer {
    items: Vec<Snapshot>,
    capacity: usize,
}

impl SnapshotBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            items: Vec::new(),
            capacity,
        }
    }

    pub fn push(&mut self, s: Snapshot) {
        if let Some(last) = self.items.last() {
            assert!(s.tick >= last.tick, "ticks must be non-decreasing");
        }
        self.items.push(s);
        if self.items.len() > self.capacity {
            self.items.remove(0);
        }
    }

    pub fn get(&self, tick: u32) -> Option<Snapshot> {
        self.items.iter().find(|s| s.tick == tick).copied()
    }

    pub fn bracketing(&self, tick: u32) -> Option<(Snapshot, Snapshot)> {
        let mut prev = None;
        let mut next = None;
        for s in &self.items {
            if s.tick <= tick {
                prev = Some(*s);
            }
            if s.tick >= tick && next.is_none() {
                next = Some(*s);
            }
        }
        match (prev, next) {
            (Some(a), Some(b)) => Some((a, b)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_brackets() {
        let mut b = SnapshotBuffer::new(8);
        b.push(Snapshot {
            tick: 1,
            x: 0.0,
            y: 0.0,
        });
        b.push(Snapshot {
            tick: 3,
            x: 2.0,
            y: 0.0,
        });
        assert_eq!(b.get(1).unwrap().x, 0.0);
        let (a, c) = b.bracketing(2).unwrap();
        assert_eq!(a.tick, 1);
        assert_eq!(c.tick, 3);
    }
}
