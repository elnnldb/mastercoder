//! Lab 03-02 — Device authorization flow states
//!
//! **WHY:** Device flow polls until user completes approval on a second device.
//! **WORKED EXAMPLE:** DeviceState advances Pending → Approved → TokenIssued (or Denied).
//! **HARD MODE:** Wipe; rebuild device_step.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    Idle,
    PendingUser,
    Approved,
    Denied,
    TokenIssued,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceEvent {
    RequestDeviceCode,
    UserApproves,
    UserDenies,
    PollToken,
}

pub fn device_step(s: DeviceState, e: DeviceEvent) -> Result<DeviceState, &'static str> {
    use DeviceEvent::*;
    use DeviceState::*;
    match (s, e) {
        (Idle, RequestDeviceCode) => Ok(PendingUser),
        (PendingUser, UserApproves) => Ok(Approved),
        (PendingUser, UserDenies) => Ok(Denied),
        (PendingUser, PollToken) => Ok(PendingUser), // still waiting
        (Approved, PollToken) => Ok(TokenIssued),
        _ => Err("invalid_transition"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_approve_then_token() {
        let mut s = DeviceState::Idle;
        s = device_step(s, DeviceEvent::RequestDeviceCode).unwrap();
        s = device_step(s, DeviceEvent::PollToken).unwrap();
        assert_eq!(s, DeviceState::PendingUser);
        s = device_step(s, DeviceEvent::UserApproves).unwrap();
        s = device_step(s, DeviceEvent::PollToken).unwrap();
        assert_eq!(s, DeviceState::TokenIssued);
    }

    #[test]
    fn device_deny() {
        let s = device_step(DeviceState::PendingUser, DeviceEvent::UserDenies).unwrap();
        assert_eq!(s, DeviceState::Denied);
    }
}
