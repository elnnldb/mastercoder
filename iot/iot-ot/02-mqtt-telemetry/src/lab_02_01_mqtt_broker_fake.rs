//! Lab 02-01 — In-process MQTT broker fake
//!
//! **WHY:** MQTT is pub/sub with topics — a fake broker teaches retain and subscribe.
//! **WORKED EXAMPLE:** subscribe then publish → handler gets payload; retain stores last.
//! **HARD MODE:** Wipe; add wildcards; teach session state.
//! Defensive/educational only — no real broker required.

use std::collections::HashMap;

pub struct FakeMqttBroker {
    subs: HashMap<String, Vec<Box<dyn FnMut(&str, &[u8])>>>,
    pub retained: HashMap<String, Vec<u8>>,
}

impl Default for FakeMqttBroker {
    fn default() -> Self { Self::new() }
}

impl FakeMqttBroker {
    pub fn new() -> Self { Self { subs: HashMap::new(), retained: HashMap::new() } }
    pub fn subscribe<F: FnMut(&str, &[u8]) + 'static>(&mut self, topic: &str, mut handler: F) {
        if let Some(payload) = self.retained.get(topic) {
            handler(topic, payload);
        }
        self.subs.entry(topic.to_string()).or_default().push(Box::new(handler));
    }
    pub fn publish(&mut self, topic: &str, payload: &[u8], retain: bool) -> usize {
        if retain {
            self.retained.insert(topic.to_string(), payload.to_vec());
        }
        let mut n = 0;
        if let Some(handlers) = self.subs.get_mut(topic) {
            for h in handlers.iter_mut() {
                h(topic, payload);
                n += 1;
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn broker() {
        let mut b = FakeMqttBroker::new();
        let got = Rc::new(RefCell::new(Vec::new()));
        let g2 = got.clone();
        b.subscribe("t/1", move |_t, p| g2.borrow_mut().push(p.to_vec()));
        assert_eq!(b.publish("t/1", b"hi", false), 1);
        assert_eq!(*got.borrow(), vec![b"hi".to_vec()]);
        b.publish("t/1", b"r", true);
        let got2 = Rc::new(RefCell::new(Vec::new()));
        let g3 = got2.clone();
        b.subscribe("t/1", move |_t, p| g3.borrow_mut().push(p.to_vec()));
        assert_eq!(*got2.borrow(), vec![b"r".to_vec()]);
    }
}

