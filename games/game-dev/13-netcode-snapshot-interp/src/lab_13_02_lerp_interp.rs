//! Lab 13-02 — Lerp interpolation
//!
//! **WHY:** Clients render between authoritative snapshots (Source-style).
//! **WORKED EXAMPLE:** Lerp positions by alpha in [0,1].
//! **HARD MODE:** Wipe; rebuild lerp + sample.

use crate::lab_13_01_tick_snapshots::{Snapshot, SnapshotBuffer};

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn sample_interpolated(buf: &SnapshotBuffer, tick: u32, frac: f32) -> Option<(f32, f32)> {
    let (a, b) = buf.bracketing(tick)?;
    if a.tick == b.tick {
        return Some((a.x, a.y));
    }
    let span = (b.tick - a.tick) as f32;
    let t = ((tick - a.tick) as f32 + frac) / span;
    Some((lerp(a.x, b.x, t), lerp(a.y, b.y, t)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoints() {
        assert!((lerp(0.0, 10.0, 0.5) - 5.0).abs() < 1e-6);
        let mut b = SnapshotBuffer::new(8);
        b.push(Snapshot {
            tick: 0,
            x: 0.0,
            y: 0.0,
        });
        b.push(Snapshot {
            tick: 2,
            x: 10.0,
            y: 0.0,
        });
        let (x, y) = sample_interpolated(&b, 1, 0.0).unwrap();
        assert!((x - 5.0).abs() < 1e-5 && y.abs() < 1e-5);
    }
}
