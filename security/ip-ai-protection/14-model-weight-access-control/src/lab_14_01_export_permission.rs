//! Lab 14-01 — Role → export permission
//!
//! **WHY:** Model weights are crown-jewel IP; export must be role-gated.
//! **WORKED EXAMPLE:** Map Role to can_export_weights bool.
//! **HARD MODE:** Wipe; rebuild Role + can_export_weights.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Viewer,
    Engineer,
    MlOps,
    SecurityAdmin,
}

pub fn can_export_weights(role: Role) -> bool {
    matches!(role, Role::MlOps | Role::SecurityAdmin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_privileged_export() {
        assert!(!can_export_weights(Role::Viewer));
        assert!(!can_export_weights(Role::Engineer));
        assert!(can_export_weights(Role::MlOps));
        assert!(can_export_weights(Role::SecurityAdmin));
    }
}
