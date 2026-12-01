//! Loss-driven bitrate adjust + clamp.

#[derive(Debug, Clone)]
pub struct Bwe { pub bitrate: u32, pub min: u32, pub max: u32 }

impl Bwe {
    pub fn new(start: u32, min: u32, max: u32) -> Result<Self, &'static str> {
        if min == 0 || max < min || start < min || start > max { return Err("bad-range"); }
        Ok(Self { bitrate: start, min, max })
    }
    pub fn on_loss(&mut self, loss_bps: u32) -> Result<u32, &'static str> {
        if loss_bps > 10_000 { return Err("bad-loss"); }
        if loss_bps >= 500 {
            self.bitrate = (self.bitrate * 85 / 100).max(self.min);
        } else if loss_bps <= 50 {
            self.bitrate = (self.bitrate.saturating_add(self.bitrate / 20)).min(self.max);
        }
        Ok(self.bitrate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loss_and_recover() {
        let mut b = Bwe::new(1_000_000, 100_000, 2_000_000).unwrap();
        let down = b.on_loss(800).unwrap();
        assert!(down < 1_000_000);
        let up = b.on_loss(10).unwrap();
        assert!(up >= down);
    }
}
