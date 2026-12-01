//! Lab 03-01 — Topic router with wildcards
//!
//! **WHY:** Topic hierarchies route events; wildcards expand fanout carefully.
//! **WORKED EXAMPLE:** 'sensors/+/temp' matches 'sensors/a/temp' not 'sensors/a/b/temp'.
//! **HARD MODE:** Wipe; add multi-level '#'; teach filter explosion.

use std::collections::HashMap;

pub fn topic_match(pattern: &str, topic: &str) -> bool {
    let pp: Vec<&str> = pattern.split('/').collect();
    let tt: Vec<&str> = topic.split('/').collect();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < pp.len() && j < tt.len() {
        if pp[i] == "#" {
            return true;
        }
        if pp[i] != "+" && pp[i] != tt[j] {
            return false;
        }
        i += 1;
        j += 1;
    }
    i == pp.len() && j == tt.len()
}

pub struct TopicBus {
    subs: HashMap<String, Vec<Box<dyn FnMut(&str, &str)>>>,
}

impl Default for TopicBus {
    fn default() -> Self { Self::new() }
}

impl TopicBus {
    pub fn new() -> Self { Self { subs: HashMap::new() } }
    pub fn subscribe<F: FnMut(&str, &str) + 'static>(&mut self, pattern: &str, handler: F) {
        self.subs.entry(pattern.to_string()).or_default().push(Box::new(handler));
    }
    pub fn publish(&mut self, topic: &str, payload: &str) -> usize {
        let mut n = 0;
        for (pattern, handlers) in self.subs.iter_mut() {
            if topic_match(pattern, topic) {
                for h in handlers.iter_mut() {
                    h(topic, payload);
                    n += 1;
                }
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
    fn match_tests() {
        assert!(topic_match("sensors/+/temp", "sensors/a/temp"));
        assert!(!topic_match("sensors/+/temp", "sensors/a/b/temp"));
        assert!(topic_match("sensors/#", "sensors/a/b"));
    }
    #[test]
    fn bus_fanout() {
        let mut bus = TopicBus::new();
        let got = Rc::new(RefCell::new(Vec::new()));
        let g2 = got.clone();
        bus.subscribe("alerts/+", move |t, p| g2.borrow_mut().push((t.to_string(), p.to_string())));
        assert_eq!(bus.publish("alerts/cpu", "90"), 1);
        assert_eq!(bus.publish("other", "1"), 0);
        assert_eq!(*got.borrow(), vec![("alerts/cpu".into(), "90".into())]);
    }
}
