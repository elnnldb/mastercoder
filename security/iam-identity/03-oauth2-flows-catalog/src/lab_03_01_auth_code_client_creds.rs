//! Lab 03-01 — Auth code + client credentials as state machines
//!
//! **WHY:** Flows are ordered states — skipping steps is how broken issuers appear.
//! **WORKED EXAMPLE:** Advance AuthCodeState / ClientCredsState only on valid events.
//! **HARD MODE:** Wipe; rebuild transitions.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthCodeState {
    Idle,
    AwaitingConsent,
    CodeIssued,
    TokenIssued,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthCodeEvent {
    StartAuthorize,
    UserConsent,
    ExchangeCode,
}

pub fn auth_code_step(s: AuthCodeState, e: AuthCodeEvent) -> Result<AuthCodeState, &'static str> {
    use AuthCodeEvent::*;
    use AuthCodeState::*;
    match (s, e) {
        (Idle, StartAuthorize) => Ok(AwaitingConsent),
        (AwaitingConsent, UserConsent) => Ok(CodeIssued),
        (CodeIssued, ExchangeCode) => Ok(TokenIssued),
        _ => Err("invalid_transition"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientCredsState {
    Idle,
    AuthenticatedClient,
    TokenIssued,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientCredsEvent {
    PresentClientAuth,
    IssueToken,
}

pub fn client_creds_step(s: ClientCredsState, e: ClientCredsEvent) -> Result<ClientCredsState, &'static str> {
    use ClientCredsEvent::*;
    use ClientCredsState::*;
    match (s, e) {
        (Idle, PresentClientAuth) => Ok(AuthenticatedClient),
        (AuthenticatedClient, IssueToken) => Ok(TokenIssued),
        _ => Err("invalid_transition"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_code_happy_path() {
        let mut s = AuthCodeState::Idle;
        s = auth_code_step(s, AuthCodeEvent::StartAuthorize).unwrap();
        s = auth_code_step(s, AuthCodeEvent::UserConsent).unwrap();
        s = auth_code_step(s, AuthCodeEvent::ExchangeCode).unwrap();
        assert_eq!(s, AuthCodeState::TokenIssued);
        assert!(auth_code_step(AuthCodeState::Idle, AuthCodeEvent::ExchangeCode).is_err());
    }

    #[test]
    fn client_creds_happy_path() {
        let mut s = ClientCredsState::Idle;
        s = client_creds_step(s, ClientCredsEvent::PresentClientAuth).unwrap();
        s = client_creds_step(s, ClientCredsEvent::IssueToken).unwrap();
        assert_eq!(s, ClientCredsState::TokenIssued);
    }
}
