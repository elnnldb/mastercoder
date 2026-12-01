//! Lab 11-01 — Proxy upgrade: admin-only, reject same impl, init once
//!
//! **WHY:** Transparent/UUPS façades: only admin upgrades; same-impl no-ops are
//! rejected; initializer runs exactly once to avoid re-init attacks.
//! **WORKED EXAMPLE:** admin sets impl `0x1` → ok; stranger fails; same impl fails.
//! **HARD MODE:** Wipe; rebuild ProxyAdmin with upgrade + initialize.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyErr {
    NotAdmin { caller: String, admin: String },
    ZeroAddress,
    SameImplementation,
    AlreadyInitialized,
    NotInitialized,
    EmptyImpl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyAdmin {
    admin: String,
    implementation: String,
    initialized: bool,
}

impl ProxyAdmin {
    pub fn new(admin: &str, impl_addr: &str) -> Result<Self, ProxyErr> {
        if is_zero(admin) || is_zero(impl_addr) {
            return Err(ProxyErr::ZeroAddress);
        }
        Ok(Self {
            admin: admin.to_string(),
            implementation: impl_addr.to_string(),
            initialized: false,
        })
    }

    pub fn admin(&self) -> &str {
        &self.admin
    }

    pub fn implementation(&self) -> &str {
        &self.implementation
    }

    pub fn initialize(&mut self, caller: &str) -> Result<(), ProxyErr> {
        self.require_admin(caller)?;
        if self.initialized {
            return Err(ProxyErr::AlreadyInitialized);
        }
        self.initialized = true;
        Ok(())
    }

    pub fn require_admin(&self, caller: &str) -> Result<(), ProxyErr> {
        if caller != self.admin {
            return Err(ProxyErr::NotAdmin {
                caller: caller.into(),
                admin: self.admin.clone(),
            });
        }
        Ok(())
    }

    pub fn upgrade_to(&mut self, caller: &str, new_impl: &str) -> Result<(), ProxyErr> {
        self.require_admin(caller)?;
        if !self.initialized {
            return Err(ProxyErr::NotInitialized);
        }
        if new_impl.trim().is_empty() || is_zero(new_impl) {
            return Err(ProxyErr::EmptyImpl);
        }
        if new_impl == self.implementation {
            return Err(ProxyErr::SameImplementation);
        }
        self.implementation = new_impl.to_string();
        Ok(())
    }
}

fn is_zero(a: &str) -> bool {
    let x = a.trim().to_ascii_lowercase();
    x.is_empty() || x == "0x0" || x.chars().filter(|c| *c != 'x').all(|c| c == '0')
}

/// Compatibility bool façade.
pub fn set_impl(admin: &str, caller: &str, impl_addr: &str) -> bool {
    caller == admin && !impl_addr.is_empty() && impl_addr != "0x0" && !is_zero(impl_addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_upgrades_after_init() {
        let mut p = ProxyAdmin::new("a", "0x1").unwrap();
        p.initialize("a").unwrap();
        p.upgrade_to("a", "0x2").unwrap();
        assert_eq!(p.implementation(), "0x2");
        assert!(set_impl("a", "a", "0x1"));
    }

    #[test]
    fn rejects_stranger_same_impl_reinit() {
        let mut p = ProxyAdmin::new("a", "0x1").unwrap();
        assert!(matches!(
            p.upgrade_to("a", "0x2"),
            Err(ProxyErr::NotInitialized)
        ));
        p.initialize("a").unwrap();
        assert!(matches!(
            p.initialize("a"),
            Err(ProxyErr::AlreadyInitialized)
        ));
        assert!(matches!(
            p.upgrade_to("b", "0x2"),
            Err(ProxyErr::NotAdmin { .. })
        ));
        assert!(matches!(
            p.upgrade_to("a", "0x1"),
            Err(ProxyErr::SameImplementation)
        ));
        assert!(!set_impl("a", "b", "0x1"));
    }
}
