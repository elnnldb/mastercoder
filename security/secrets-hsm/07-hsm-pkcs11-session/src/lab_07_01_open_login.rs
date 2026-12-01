//! Lab 07-01 — Open + login session
//!
//! **WHY:** PKCS#11 operations require an open session and (usually) login.
//! **WORKED EXAMPLE:** Session state machine: Closed → Open → LoggedIn.
//! **HARD MODE:** Wipe; rebuild transitions from SessionState alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Closed,
    Open,
    LoggedIn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub slot_id: u64,
    pub state: SessionState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pkcs11Error {
    AlreadyOpen,
    NotOpen,
    AlreadyLoggedIn,
    BadPin,
}

impl Session {
    pub fn new(slot_id: u64) -> Self {
        Self {
            slot_id,
            state: SessionState::Closed,
        }
    }

    pub fn open(&mut self) -> Result<(), Pkcs11Error> {
        match self.state {
            SessionState::Closed => {
                self.state = SessionState::Open;
                Ok(())
            }
            _ => Err(Pkcs11Error::AlreadyOpen),
        }
    }

    pub fn login(&mut self, pin: &str) -> Result<(), Pkcs11Error> {
        match self.state {
            SessionState::Open => {
                if pin.is_empty() {
                    return Err(Pkcs11Error::BadPin);
                }
                self.state = SessionState::LoggedIn;
                Ok(())
            }
            SessionState::Closed => Err(Pkcs11Error::NotOpen),
            SessionState::LoggedIn => Err(Pkcs11Error::AlreadyLoggedIn),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_then_login() {
        let mut s = Session::new(0);
        s.open().unwrap();
        s.login("1234").unwrap();
        assert_eq!(s.state, SessionState::LoggedIn);
    }

    #[test]
    fn login_without_open_fails() {
        let mut s = Session::new(0);
        assert_eq!(s.login("1234"), Err(Pkcs11Error::NotOpen));
    }
}
