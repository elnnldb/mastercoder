//! Lab 18-02 — Raft prevLog consistency
//!
//! **WHY:** Append without prev match forks the replicated log.
//! **WORKED EXAMPLE:** prevIndex=3 prevTerm=2 must equal log[3].term.
//! **HARD MODE:** Wipe; implement conflict truncation sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub term: u64,
    pub cmd: String,
}

pub fn append_ok(log: &[Entry], prev_index: usize, prev_term: u64) -> bool {
    if prev_index == 0 {
        return true; // empty prev = start of log in this sketch (1-based raft often)
    }
    match log.get(prev_index - 1) {
        Some(e) => e.term == prev_term,
        None => false,
    }
}

pub fn try_append<'a>(log: &'a mut Vec<Entry>, prev_index: usize, prev_term: u64, entries: &[Entry]) -> bool {
    if !append_ok(log, prev_index, prev_term) {
        return false;
    }
    log.truncate(prev_index);
    log.extend(entries.iter().cloned());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(term: u64, cmd: &str) -> Entry { Entry { term, cmd: cmd.into() } }

    #[test]
    fn match_allows_append() {
        let mut log = vec![e(1, "a"), e(2, "b"), e(2, "c")];
        assert!(try_append(&mut log, 3, 2, &[e(3, "d")]));
        assert_eq!(log.len(), 4);
        assert_eq!(log[3].cmd, "d");
    }

    #[test]
    fn mismatch_rejects() {
        let mut log = vec![e(1, "a"), e(2, "b")];
        assert!(!try_append(&mut log, 2, 9, &[e(3, "x")]));
        assert_eq!(log.len(), 2);
    }
}
