//! Lab 06-01 — Event bus
//!
//! **WHY:** Decouple producers from consumers via typed topics.
//! **WORKED EXAMPLE:** publish OrderPlaced; two handlers fire in order.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

pub struct EventBus {
    subs: HashMap<String, Vec<Box<dyn Fn(&HashMap<String, String>)>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self { subs: HashMap::new() }
    }

    pub fn subscribe<F>(&mut self, topic: &str, handler: F)
    where
        F: Fn(&HashMap<String, String>) + 'static,
    {
        self.subs.entry(topic.to_string()).or_default().push(Box::new(handler));
    }

    pub fn publish(&self, topic: &str, payload: &HashMap<String, String>) -> usize {
        match self.subs.get(topic) {
            Some(hs) => {
                for h in hs {
                    h(payload);
                }
                hs.len()
            }
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn fanout() {
        let mut bus = EventBus::new();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s1 = seen.clone();
        bus.subscribe("OrderPlaced", move |p| s1.borrow_mut().push(format!("a:{}", p["id"])));
        let s2 = seen.clone();
        bus.subscribe("OrderPlaced", move |p| s2.borrow_mut().push(format!("b:{}", p["id"])));
        let payload = HashMap::from([("id".into(), "1".into())]);
        assert_eq!(bus.publish("OrderPlaced", &payload), 2);
        assert_eq!(*seen.borrow(), vec!["a:1".to_string(), "b:1".to_string()]);
        assert_eq!(bus.publish("Other", &HashMap::new()), 0);
    }
}
