//! Lab 07-02 — Cross-tenant isolation deny
//!
//! **WHY:** Explicit deny when a lookup tries another tenant's key space.
//! **WORKED EXAMPLE:** require_same_tenant before returning cached value.
//! **HARD MODE:** Wipe; rebuild Isolation + require_same_tenant.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isolation {
    Ok,
    DenyCrossTenant,
}

pub fn require_same_tenant(request_tenant: &str, key_tenant: &str) -> Isolation {
    if request_tenant.is_empty() || key_tenant.is_empty() {
        return Isolation::DenyCrossTenant;
    }
    if request_tenant == key_tenant {
        Isolation::Ok
    } else {
        Isolation::DenyCrossTenant
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_ok() {
        assert_eq!(require_same_tenant("a", "a"), Isolation::Ok);
    }

    #[test]
    fn cross_or_empty_deny() {
        assert_eq!(require_same_tenant("a", "b"), Isolation::DenyCrossTenant);
        assert_eq!(require_same_tenant("", "a"), Isolation::DenyCrossTenant);
    }
}
