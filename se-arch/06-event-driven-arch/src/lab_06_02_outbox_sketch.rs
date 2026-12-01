//! Lab 06-02 — Outbox sketch
//!
//! **WHY:** Dual-write races lose events. Outbox records then drains atomically-ish.
//! **WORKED EXAMPLE:** save entity + outbox row; drain publishes and marks sent.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct OutboxRow {
    pub id: u64,
    pub topic: String,
    pub payload: HashMap<String, String>,
    pub sent: bool,
}

#[derive(Debug, Default)]
pub struct Outbox {
    pub rows: Vec<OutboxRow>,
    n: u64,
}

impl Outbox {
    pub fn enqueue(&mut self, topic: &str, payload: HashMap<String, String>) -> u64 {
        self.n += 1;
        self.rows.push(OutboxRow {
            id: self.n,
            topic: topic.into(),
            payload,
            sent: false,
        });
        self.n
    }

    pub fn pending(&self) -> Vec<&OutboxRow> {
        self.rows.iter().filter(|r| !r.sent).collect()
    }

    pub fn drain<F>(&mut self, mut publish: F) -> usize
    where
        F: FnMut(&str, &HashMap<String, String>),
    {
        let mut count = 0;
        for r in self.rows.iter_mut().filter(|r| !r.sent) {
            publish(&r.topic, &r.payload);
            r.sent = true;
            count += 1;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outbox_drain() {
        let mut box_ = Outbox::default();
        box_.enqueue("t", HashMap::from([("x".into(), "1".into())]));
        box_.enqueue("t", HashMap::from([("x".into(), "2".into())]));
        let mut published = Vec::new();
        let n = box_.drain(|t, p| published.push((t.to_string(), p.clone())));
        assert_eq!(n, 2);
        assert_eq!(published.len(), 2);
        assert_eq!(box_.drain(|_, _| {}), 0);
    }
}
