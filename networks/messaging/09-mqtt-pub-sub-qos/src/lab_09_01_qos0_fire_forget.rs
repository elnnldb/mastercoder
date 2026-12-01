//! Lab 09-01 — MQTT QoS 0 fire-and-forget
//!
//! **WHY:** QoS 0 publishes once with no PUBACK (MQTT OASIS).
//! **WORKED EXAMPLE:** Session records publish without awaiting ack.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Default)]
pub struct Qos0Session {
    pub published: Vec<(String, Vec<u8>)>,
}

impl Qos0Session {
    pub fn publish(&mut self, topic: &str, payload: &[u8]) {
        self.published.push((topic.to_string(), payload.to_vec()));
    }

    pub fn awaiting_ack(&self) -> usize {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fire_and_forget_no_ack_wait() {
        let mut s = Qos0Session::default();
        s.publish("sensors/temp", b"21");
        assert_eq!(s.published.len(), 1);
        assert_eq!(s.awaiting_ack(), 0);
    }
}
