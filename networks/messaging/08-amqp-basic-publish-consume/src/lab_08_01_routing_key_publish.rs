//! Lab 08-01 — AMQP publish with routing key
//!
//! **WHY:** Topic exchanges route by routing key (OASIS AMQP semantics sketch).
//! **WORKED EXAMPLE:** Match publish key against binding pattern (`*` one word).
//! **HARD MODE:** Wipe; rebuild matcher — deeper than protocols track framing.

pub fn routing_matches(binding: &str, routing_key: &str) -> bool {
    let b: Vec<&str> = binding.split('.').collect();
    let k: Vec<&str> = routing_key.split('.').collect();
    if b.len() != k.len() {
        return false;
    }
    b.iter().zip(k.iter()).all(|(bp, kp)| *bp == "*" || *bp == *kp)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publish {
    pub exchange: String,
    pub routing_key: String,
    pub body: Vec<u8>,
}

pub fn publish_ok(p: &Publish) -> bool {
    !p.exchange.is_empty() && !p.routing_key.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_matches_one_word() {
        assert!(routing_matches("orders.*.created", "orders.us.created"));
        assert!(!routing_matches("orders.*.created", "orders.us.ca.created"));
        assert!(!routing_matches("orders.us.created", "orders.eu.created"));
    }

    #[test]
    fn publish_requires_key() {
        let p = Publish {
            exchange: "ex".into(),
            routing_key: "a.b".into(),
            body: b"x".to_vec(),
        };
        assert!(publish_ok(&p));
        assert!(!publish_ok(&Publish {
            exchange: "ex".into(),
            routing_key: String::new(),
            body: vec![],
        }));
    }
}
