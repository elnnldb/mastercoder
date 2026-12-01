//! Lab 00-03 — Choose the right structure (by operation)
//!
//! **Why this matters:** Rust forces you to pay for the operation profile you pick.
//! A `Vec` wins random indexing; a `VecDeque` wins both-end queueing; maps trade
//! order vs hash cost. Matching workload to structure avoids accidental O(n) hot paths.
//!
//! **Worked example:** Frequent `push_front` on a `Vec` shifts the whole buffer — O(n) each.
//! Same workload on `VecDeque` is O(1) amortized.
//!
//! **Complexity:** `pick_structure` is `O(1)` pattern matching on workload tags.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Structure {
    Vec,
    VecDeque,
    LinkedList,
    HashMap,
    BTreeMap,
}

/// Pick the best default structure for the described workload.
pub fn pick_structure(workload: &str) -> Structure {
    match workload {
        "random_index_access" => Structure::Vec,
        "push_pop_both_ends" => Structure::VecDeque,
        "expected_o1_keyed_lookup" => Structure::HashMap,
        "ordered_keys_range_scan" => Structure::BTreeMap,
        "splice_in_middle_with_cursor" => Structure::LinkedList,
        _ => Structure::Vec,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks() {
        assert_eq!(pick_structure("random_index_access"), Structure::Vec);
        assert_eq!(pick_structure("push_pop_both_ends"), Structure::VecDeque);
        assert_eq!(pick_structure("expected_o1_keyed_lookup"), Structure::HashMap);
        assert_eq!(pick_structure("ordered_keys_range_scan"), Structure::BTreeMap);
        assert_eq!(pick_structure("splice_in_middle_with_cursor"), Structure::LinkedList);
    }
}