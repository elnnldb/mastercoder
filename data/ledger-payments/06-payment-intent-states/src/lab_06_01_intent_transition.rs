//! Lab 06-01 — payment intent state machine
//!
//! **WHY:** Intents move Created → Authorized → Captured | Void. Illegal
//! edges (e.g. Captured → Authorized) must hard-error, never silently coerce.
//! **WORKED EXAMPLE:** Created--authorize→Authorized--capture→Captured.
//! Created--capture→ IllegalTransition.
//! **HARD MODE:** Wipe; rebuild `PaymentIntent::transition`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentState {
    Created,
    Authorized,
    Captured,
    Void,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentEvent {
    Authorize,
    Capture,
    Void,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionErr {
    IllegalTransition {
        from: IntentState,
        event: IntentEvent,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentIntent {
    pub id: String,
    pub state: IntentState,
    pub amount_minor: i64,
    pub currency: String,
}

impl PaymentIntent {
    pub fn new(id: impl Into<String>, amount_minor: i64, currency: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            state: IntentState::Created,
            amount_minor,
            currency: currency.into(),
        }
    }

    pub fn transition(&mut self, event: IntentEvent) -> Result<IntentState, TransitionErr> {
        let next = match (self.state, event) {
            (IntentState::Created, IntentEvent::Authorize) => IntentState::Authorized,
            (IntentState::Created, IntentEvent::Void) => IntentState::Void,
            (IntentState::Authorized, IntentEvent::Capture) => IntentState::Captured,
            (IntentState::Authorized, IntentEvent::Void) => IntentState::Void,
            (from, event) => {
                return Err(TransitionErr::IllegalTransition { from, event });
            }
        };
        self.state = next;
        Ok(next)
    }
}

pub fn can_transition(from: IntentState, event: IntentEvent) -> bool {
    PaymentIntent {
        id: "_".into(),
        state: from,
        amount_minor: 0,
        currency: "USD".into(),
    }
    .clone()
    .transition(event)
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_created_to_captured() {
        let mut pi = PaymentIntent::new("pi_1", 5000, "USD");
        assert_eq!(pi.state, IntentState::Created);
        assert_eq!(pi.transition(IntentEvent::Authorize).unwrap(), IntentState::Authorized);
        assert_eq!(pi.transition(IntentEvent::Capture).unwrap(), IntentState::Captured);
        assert!(can_transition(IntentState::Created, IntentEvent::Authorize));
    }

    #[test]
    fn illegal_capture_from_created() {
        let mut pi = PaymentIntent::new("pi_2", 100, "EUR");
        assert!(matches!(
            pi.transition(IntentEvent::Capture),
            Err(TransitionErr::IllegalTransition {
                from: IntentState::Created,
                event: IntentEvent::Capture
            })
        ));
        assert_eq!(pi.state, IntentState::Created);
    }

    #[test]
    fn void_from_authorized() {
        let mut pi = PaymentIntent::new("pi_3", 1, "GBP");
        pi.transition(IntentEvent::Authorize).unwrap();
        assert_eq!(pi.transition(IntentEvent::Void).unwrap(), IntentState::Void);
    }
}
