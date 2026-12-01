//! Lab 03-02 — Fan-out isolation
//!
//! **WHY:** One slow/broken subscriber must not poison the bus for others.
//! **WORKED EXAMPLE:** handler A raises; handler B still receives.
//! **HARD MODE:** Wipe; add per-sub queue; teach isolation vs shared thread.

pub struct Fanout {
    handlers: Vec<Box<dyn FnMut(&str) -> Result<(), ()>>>,
    pub errors: usize,
}

impl Default for Fanout {
    fn default() -> Self { Self::new() }
}

impl Fanout {
    pub fn new() -> Self { Self { handlers: Vec::new(), errors: 0 } }
    pub fn subscribe<F: FnMut(&str) -> Result<(), ()> + 'static>(&mut self, handler: F) {
        self.handlers.push(Box::new(handler));
    }
    pub fn publish(&mut self, payload: &str) {
        for h in self.handlers.iter_mut() {
            if h(payload).is_err() {
                self.errors += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn isolation() {
        let mut f = Fanout::new();
        let ok = Rc::new(RefCell::new(Vec::new()));
        f.subscribe(|_| Err(()));
        let o2 = ok.clone();
        f.subscribe(move |p| { o2.borrow_mut().push(p.to_string()); Ok(()) });
        f.publish("x");
        assert_eq!(*ok.borrow(), vec!["x".to_string()]);
        assert_eq!(f.errors, 1);
    }
}
