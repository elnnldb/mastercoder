//! Lab 04-01 — onlyOwner / renounce / zero-address reject
//!
//! **WHY:** Ownable patterns gate privileged ops on `msg.sender == owner`.
//! Renounce sets owner to zero; zero-address owner/sender must be rejected on set.
//! **WORKED EXAMPLE:** owner=`0xa` can `assert_owner`; stranger fails; renounce locks.
//! **HARD MODE:** Wipe; rebuild Ownable with transfer/renounce + typed errors.

pub const ZERO: &str = "0x0000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthErr {
    NotOwner { sender: String, owner: String },
    ZeroAddress,
    AlreadyRenounced,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ownable {
    owner: String,
    renounced: bool,
}

impl Ownable {
    pub fn new(owner: &str) -> Result<Self, AuthErr> {
        if is_zero(owner) {
            return Err(AuthErr::ZeroAddress);
        }
        Ok(Self {
            owner: owner.to_string(),
            renounced: false,
        })
    }

    pub fn owner(&self) -> &str {
        if self.renounced {
            ZERO
        } else {
            &self.owner
        }
    }

    pub fn assert_owner(&self, sender: &str) -> Result<(), AuthErr> {
        if self.renounced || is_zero(self.owner()) {
            return Err(AuthErr::AlreadyRenounced);
        }
        if sender != self.owner() {
            return Err(AuthErr::NotOwner {
                sender: sender.into(),
                owner: self.owner().into(),
            });
        }
        Ok(())
    }

    pub fn transfer_ownership(&mut self, sender: &str, new_owner: &str) -> Result<(), AuthErr> {
        self.assert_owner(sender)?;
        if is_zero(new_owner) {
            return Err(AuthErr::ZeroAddress);
        }
        self.owner = new_owner.to_string();
        Ok(())
    }

    pub fn renounce(&mut self, sender: &str) -> Result<(), AuthErr> {
        self.assert_owner(sender)?;
        self.renounced = true;
        self.owner = ZERO.to_string();
        Ok(())
    }
}

pub fn is_zero(addr: &str) -> bool {
    let a = addr.trim().to_ascii_lowercase();
    a.is_empty() || a == "0x0" || a == ZERO || a.chars().all(|c| c == '0' || c == 'x')
}

/// Compatibility bool façade.
pub fn only_owner(sender: &str, owner: &str) -> bool {
    !is_zero(sender) && !is_zero(owner) && sender == owner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_ops_and_renounce() {
        let mut o = Ownable::new("0xa").unwrap();
        assert!(o.assert_owner("0xa").is_ok());
        o.transfer_ownership("0xa", "0xb").unwrap();
        assert_eq!(o.owner(), "0xb");
        o.renounce("0xb").unwrap();
        assert_eq!(o.owner(), ZERO);
        assert!(matches!(
            o.assert_owner("0xb"),
            Err(AuthErr::AlreadyRenounced)
        ));
        assert!(only_owner("0xa", "0xa"));
    }

    #[test]
    fn rejects_stranger_and_zero() {
        let o = Ownable::new("0xa").unwrap();
        assert!(matches!(
            o.assert_owner("0xb"),
            Err(AuthErr::NotOwner { .. })
        ));
        assert!(matches!(Ownable::new(ZERO), Err(AuthErr::ZeroAddress)));
        assert!(!only_owner("0xb", "0xa"));
        assert!(!only_owner(ZERO, "0xa"));
    }
}
