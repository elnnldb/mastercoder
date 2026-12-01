//! Lab 00-02 — Realtime constraint checklist
//!
//! **WHY:** Engine cores must classify work as hard-realtime-safe vs deferred.
//! **WORKED EXAMPLE:** Constraint flags + gate for frame-critical work.
//! **HARD MODE:** Wipe; rebuild constraint enum + gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkClass {
    FrameCritical,
    Deferrable,
    Background,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constraints {
    pub alloc_allowed: bool,
    pub blocking_io_allowed: bool,
    pub work: WorkClass,
}

/// Frame-critical path: no alloc, no blocking I/O.
pub fn frame_critical_ok(c: &Constraints) -> bool {
    c.work == WorkClass::FrameCritical && !c.alloc_allowed && !c.blocking_io_allowed
}

pub fn classify(name: &str) -> WorkClass {
    match name {
        "physics" | "input" | "render_submit" => WorkClass::FrameCritical,
        "animation_bake" | "navmesh_rebuild" => WorkClass::Deferrable,
        "asset_cook" | "telemetry_flush" => WorkClass::Background,
        _ => WorkClass::Deferrable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_critical_gate() {
        let ok = Constraints {
            alloc_allowed: false,
            blocking_io_allowed: false,
            work: WorkClass::FrameCritical,
        };
        assert!(frame_critical_ok(&ok));
        let bad = Constraints {
            alloc_allowed: true,
            blocking_io_allowed: false,
            work: WorkClass::FrameCritical,
        };
        assert!(!frame_critical_ok(&bad));
    }

    #[test]
    fn classify_known() {
        assert_eq!(classify("physics"), WorkClass::FrameCritical);
        assert_eq!(classify("asset_cook"), WorkClass::Background);
        assert_eq!(classify("unknown"), WorkClass::Deferrable);
    }
}
