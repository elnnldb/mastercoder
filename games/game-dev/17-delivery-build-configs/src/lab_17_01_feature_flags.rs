//! Lab 17-01 — FeatureFlags
//!
//! **WHY:** Build/runtime toggles gate debug overlays and expensive paths.
//! **WORKED EXAMPLE:** Flag set query.
//! **HARD MODE:** Wipe; rebuild flag bitset.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeatureFlags {
    bits: u32,
}

pub const FLAG_DEBUG_DRAW: u32 = 1 << 0;
pub const FLAG_PROFILER: u32 = 1 << 1;
pub const FLAG_NET_LOG: u32 = 1 << 2;
pub const FLAG_ASSERTS: u32 = 1 << 3;

impl FeatureFlags {
    pub fn new(bits: u32) -> Self {
        Self { bits }
    }

    pub fn enabled(self, flag: u32) -> bool {
        self.bits & flag != 0
    }

    pub fn with(self, flag: u32) -> Self {
        Self {
            bits: self.bits | flag,
        }
    }

    pub fn without(self, flag: u32) -> Self {
        Self {
            bits: self.bits & !flag,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_flags() {
        let f = FeatureFlags::new(0).with(FLAG_DEBUG_DRAW).with(FLAG_PROFILER);
        assert!(f.enabled(FLAG_DEBUG_DRAW));
        assert!(!f.without(FLAG_PROFILER).enabled(FLAG_PROFILER));
    }
}
