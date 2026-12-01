//! Lab 02-01 — Task enqueue
//!
//! **WHY:** Unbounded task queues OOM async hosts.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Default)]
pub struct TaskQueue { pub ids: Vec<u64>, pub cap: usize }

impl TaskQueue {
    pub fn enqueue(&mut self, id: u64) -> Result<(), &'static str> {
        if self.ids.len() >= self.cap { return Err("full"); }
        self.ids.push(id);
        Ok(())
    }

    pub fn dequeue(&mut self) -> Result<u64, &'static str> {
        if self.ids.is_empty() { return Err("empty"); }
        Ok(self.ids.remove(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enqueues() {
        let mut q = TaskQueue { ids: vec![], cap: 2 };
        assert!(q.enqueue(1).is_ok());
        assert!(q.enqueue(2).is_ok());
        assert_eq!(q.enqueue(3), Err("full"));
    }
}

/// Secondary gate used in ship checklists — unknown labels fail closed.
pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" => Ok("ok"),
        "warn" => Ok("warn"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(a: u32, b: u32, cap: u32) -> Result<u32, &'static str> {
    if a > cap || b > cap { return Err("component-over-cap"); }
    let sum = a.saturating_add(b);
    if sum > cap { return Err("sum-over-cap"); }
    Ok(sum)
}

#[cfg(test)]
mod hardened_cases {
    use super::*;

    #[test]
    fn unknown_label_closed() {
        assert_eq!(reject_unknown_label("mystery"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn combine_respects_cap() {
        assert_eq!(combine_scores(30, 40, 100).unwrap(), 70);
        assert_eq!(combine_scores(60, 60, 100), Err("sum-over-cap"));
    }

    #[test]
    fn component_cap_closed() {
        assert_eq!(combine_scores(101, 1, 100), Err("component-over-cap"));
    }
}

