//! Lab 00-01 — Store-and-forward vs pub/sub vs SMSC
//!
//! **WHY:** Messaging systems differ by who stores, who fans out, who terminates SMS.
//! **WORKED EXAMPLE:** Classify pattern + ownership of concerns.
//! **HARD MODE:** Wipe; rebuild classification.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    StoreAndForward,
    PubSub,
    Smsc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    PersistUntilAck,
    FanoutByTopic,
    TerminateSmsToMsisdn,
    BrokerRoutingKey,
    PduSessionWithEsme,
}

pub fn owns(pattern: Pattern, concern: Concern) -> bool {
    match (pattern, concern) {
        (Pattern::StoreAndForward, Concern::PersistUntilAck) => true,
        (Pattern::StoreAndForward, Concern::FanoutByTopic) => false,
        (Pattern::StoreAndForward, Concern::TerminateSmsToMsisdn) => false,
        (Pattern::StoreAndForward, Concern::BrokerRoutingKey) => false,
        (Pattern::StoreAndForward, Concern::PduSessionWithEsme) => false,
        (Pattern::PubSub, Concern::FanoutByTopic) => true,
        (Pattern::PubSub, Concern::BrokerRoutingKey) => true,
        (Pattern::PubSub, Concern::PersistUntilAck) => false,
        (Pattern::PubSub, Concern::TerminateSmsToMsisdn) => false,
        (Pattern::PubSub, Concern::PduSessionWithEsme) => false,
        (Pattern::Smsc, Concern::TerminateSmsToMsisdn) => true,
        (Pattern::Smsc, Concern::PduSessionWithEsme) => true,
        (Pattern::Smsc, Concern::PersistUntilAck) => true,
        (Pattern::Smsc, Concern::FanoutByTopic) => false,
        (Pattern::Smsc, Concern::BrokerRoutingKey) => false,
    }
}

pub fn classify(label: &str) -> Option<Pattern> {
    match label {
        "store-forward" | "queue" | "smtp-like" => Some(Pattern::StoreAndForward),
        "pubsub" | "mqtt" | "amqp-topic" => Some(Pattern::PubSub),
        "smsc" | "smpp" | "short-message" => Some(Pattern::Smsc),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smsc_terminates_sms_and_holds_esme() {
        assert!(owns(Pattern::Smsc, Concern::TerminateSmsToMsisdn));
        assert!(owns(Pattern::Smsc, Concern::PduSessionWithEsme));
        assert!(!owns(Pattern::Smsc, Concern::FanoutByTopic));
    }

    #[test]
    fn pubsub_fans_out() {
        assert!(owns(Pattern::PubSub, Concern::FanoutByTopic));
        assert_eq!(classify("mqtt"), Some(Pattern::PubSub));
    }

    #[test]
    fn store_forward_persists() {
        assert!(owns(Pattern::StoreAndForward, Concern::PersistUntilAck));
        assert!(classify("unknown").is_none());
    }
}
