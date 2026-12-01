//! Lab 17-02 — Dev/Profile/Release
//!
//! **WHY:** Delivery configs map profiles → default feature flags.
//! **WORKED EXAMPLE:** Profile enum → FeatureFlags.
//! **HARD MODE:** Wipe; rebuild profile map.

use crate::lab_17_01_feature_flags::{
    FeatureFlags, FLAG_ASSERTS, FLAG_DEBUG_DRAW, FLAG_NET_LOG, FLAG_PROFILER,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildProfile {
    Dev,
    Profile,
    Release,
}

pub fn flags_for(profile: BuildProfile) -> FeatureFlags {
    match profile {
        BuildProfile::Dev => FeatureFlags::new(0)
            .with(FLAG_DEBUG_DRAW)
            .with(FLAG_PROFILER)
            .with(FLAG_NET_LOG)
            .with(FLAG_ASSERTS),
        BuildProfile::Profile => FeatureFlags::new(0).with(FLAG_PROFILER).with(FLAG_ASSERTS),
        BuildProfile::Release => FeatureFlags::new(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_differ() {
        let d = flags_for(BuildProfile::Dev);
        let p = flags_for(BuildProfile::Profile);
        let r = flags_for(BuildProfile::Release);
        assert!(d.enabled(FLAG_DEBUG_DRAW));
        assert!(p.enabled(FLAG_PROFILER));
        assert!(!p.enabled(FLAG_DEBUG_DRAW));
        assert!(!r.enabled(FLAG_PROFILER));
        assert!(!r.enabled(FLAG_ASSERTS));
    }
}
