//! Lab 08-02 — Stream sketch
//!
//! **WHY:** Async consumers prefer Stream over collecting all pages eagerly.
//! **WORKED EXAMPLE:** poll-based ItemStream without futures crate.
//! **HARD MODE:** rebuild; model backpressure as Pending.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poll<T> {
    Ready(Option<T>),
    Pending,
}

pub struct ItemStream {
    items: Vec<String>,
    delay: u32,
}

impl ItemStream {
    pub fn new(items: Vec<String>, initial_delay: u32) -> Self {
        let mut items = items;
        items.reverse();
        Self {
            items,
            delay: initial_delay,
        }
    }

    pub fn poll_next(&mut self) -> Poll<String> {
        if self.delay > 0 {
            self.delay -= 1;
            return Poll::Pending;
        }
        Poll::Ready(self.items.pop())
    }
}

pub fn collect_all(mut s: ItemStream) -> Vec<String> {
    let mut out = Vec::new();
    loop {
        match s.poll_next() {
            Poll::Pending => continue,
            Poll::Ready(Some(v)) => out.push(v),
            Poll::Ready(None) => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_collect() {
        let s = ItemStream::new(vec!["x".into(), "y".into()], 2);
        assert_eq!(collect_all(s), vec!["x", "y"]);
    }
}
