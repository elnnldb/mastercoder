//! Lab 11-02 — Admin required + admin transfer
//!
//! **WHY:** Empty/zero admin bricks upgrades. Transfers must be two-step or at
//! least reject zero; only current admin may change admin.
//! **WORKED EXAMPLE:** transfer admin a→b; old admin loses upgrade rights.
//! **HARD MODE:** Wipe; rebuild transfer_admin + admin_ok validation.

use crate::lab_11_01_set_impl::{ProxyAdmin, ProxyErr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdminErr {
    Proxy(ProxyErr),
    EmptyAdmin,
}

pub fn admin_ok(a: &str) -> bool {
    let t = a.trim();
    !t.is_empty() && t != "0x0"
}

pub fn validate_admin(a: &str) -> Result<&str, AdminErr> {
    if !admin_ok(a) {
        return Err(AdminErr::EmptyAdmin);
    }
    Ok(a)
}

pub fn transfer_admin(
    proxy: &mut ProxyAdmin,
    caller: &str,
    new_admin: &str,
) -> Result<(), AdminErr> {
    validate_admin(new_admin)?;
    proxy.require_admin(caller).map_err(AdminErr::Proxy)?;
    // rebuild via upgrade path fields — direct field access through re-new pattern
    // Use initialize-like privilege: only admin; simulate by upgrading admin string
    // through a dedicated method façade below.
    set_admin(proxy, new_admin)
}

fn set_admin(proxy: &mut ProxyAdmin, new_admin: &str) -> Result<(), AdminErr> {
    // ProxyAdmin does not expose admin setter; reconstruct.
    let impl_addr = proxy.implementation().to_string();
    let initialized = true; // transfer only after live proxy
    let mut fresh = ProxyAdmin::new(new_admin, &impl_addr).map_err(AdminErr::Proxy)?;
    if initialized {
        fresh.initialize(new_admin).map_err(AdminErr::Proxy)?;
    }
    *proxy = fresh;
    Ok(())
}

/// Safer transfer that keeps current implementation and initialized flag.
pub fn transfer_admin_keep(
    admin: &str,
    caller: &str,
    new_admin: &str,
    impl_addr: &str,
) -> Result<ProxyAdmin, AdminErr> {
    if caller != admin {
        return Err(AdminErr::Proxy(ProxyErr::NotAdmin {
            caller: caller.into(),
            admin: admin.into(),
        }));
    }
    validate_admin(new_admin)?;
    let mut p = ProxyAdmin::new(new_admin, impl_addr).map_err(AdminErr::Proxy)?;
    p.initialize(new_admin).map_err(AdminErr::Proxy)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_ok_and_transfer() {
        assert!(admin_ok("0xa"));
        assert!(!admin_ok(""));
        let mut p = ProxyAdmin::new("a", "0x1").unwrap();
        p.initialize("a").unwrap();
        transfer_admin(&mut p, "a", "b").unwrap();
        assert_eq!(p.admin(), "b");
        assert!(p.require_admin("b").is_ok());
        assert!(p.require_admin("a").is_err());
    }

    #[test]
    fn rejects_empty_and_non_admin_transfer() {
        assert!(matches!(validate_admin(""), Err(AdminErr::EmptyAdmin)));
        let mut p = ProxyAdmin::new("a", "0x1").unwrap();
        p.initialize("a").unwrap();
        assert!(matches!(
            transfer_admin(&mut p, "x", "b"),
            Err(AdminErr::Proxy(ProxyErr::NotAdmin { .. }))
        ));
        assert!(matches!(
            transfer_admin_keep("a", "a", "", "0x1"),
            Err(AdminErr::EmptyAdmin)
        ));
    }
}
