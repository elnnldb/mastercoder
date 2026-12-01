//! Lab 09-01 — Clip states
//!
//! **WHY:** Animation clips are named states with duration.
//! **WORKED EXAMPLE:** Clip registry + time wrap.
//! **HARD MODE:** Wipe; rebuild clip table.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClipId {
    Idle,
    Walk,
    Jump,
}

#[derive(Debug, Clone, Copy)]
pub struct Clip {
    pub id: ClipId,
    pub duration: f32,
    pub looping: bool,
}

pub fn sample_time(clip: &Clip, t: f32) -> f32 {
    if clip.duration <= 0.0 {
        return 0.0;
    }
    if clip.looping {
        t.rem_euclid(clip.duration)
    } else {
        t.clamp(0.0, clip.duration)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loops_and_clamps() {
        let walk = Clip {
            id: ClipId::Walk,
            duration: 1.0,
            looping: true,
        };
        assert!((sample_time(&walk, 1.25) - 0.25).abs() < 1e-5);
        let jump = Clip {
            id: ClipId::Jump,
            duration: 0.5,
            looping: false,
        };
        assert!((sample_time(&jump, 2.0) - 0.5).abs() < 1e-5);
    }
}
