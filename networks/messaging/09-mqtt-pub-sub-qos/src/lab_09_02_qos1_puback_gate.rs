//! Lab 09-02 — MQTT QoS 1 PUBACK gate
//!
//! **WHY:** QoS 1 requires PUBACK before considering delivery complete.
//! **WORKED EXAMPLE:** Inflight map keyed by packet id; PUBACK clears.
//! **HARD MODE:** Wipe; rebuild gate.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Qos1Session {
    inflight: HashMap<u16, (String, Vec<u8>)>,
}

impl Qos1Session {
    pub fn publish(&mut self, packet_id: u16, topic: &str, payload: &[u8]) -> Result<(), &'static str> {
        if self.inflight.contains_key(&packet_id) {
            return Err("packet_id in use");
        }
        self.inflight
            .insert(packet_id, (topic.to_string(), payload.to_vec()));
        Ok(())
    }

    pub fn puback(&mut self, packet_id: u16) -> bool {
        self.inflight.remove(&packet_id).is_some()
    }

    pub fn inflight_count(&self) -> usize {
        self.inflight.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_puback() {
        let mut s = Qos1Session::default();
        s.publish(1, "t", b"x").unwrap();
        assert_eq!(s.inflight_count(), 1);
        assert!(s.puback(1));
        assert_eq!(s.inflight_count(), 0);
        assert!(!s.puback(1));
    }

    #[test]
    fn rejects_duplicate_packet_id() {
        let mut s = Qos1Session::default();
        s.publish(2, "t", b"a").unwrap();
        assert!(s.publish(2, "t", b"b").is_err());
    }
}
