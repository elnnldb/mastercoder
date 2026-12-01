//! Classify isolation anomalies under RC vs RR sketches.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level { ReadCommitted, RepeatableRead }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anomaly { DirtyRead, NonRepeatable, Phantom, None }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEvent {
    pub op: &'static str, // r(x)/w(x)/c/a
    pub key: &'static str,
    pub tx: u8,
}

pub fn classify(level: Level, events: &[HistoryEvent]) -> Anomaly {
    // Toy classifiers for teaching catalogs — not a full serializability prover.
    let mut written_uncommitted: Vec<(u8, &str)> = Vec::new();
    let mut reads: Vec<(u8, &str, usize)> = Vec::new();
    for (i, e) in events.iter().enumerate() {
        match e.op {
            "w" => written_uncommitted.push((e.tx, e.key)),
            "c" => written_uncommitted.retain(|(t, _)| *t != e.tx),
            "a" => written_uncommitted.retain(|(t, _)| *t != e.tx),
            "r" => {
                if written_uncommitted.iter().any(|(t, k)| *t != e.tx && *k == e.key) {
                    return Anomaly::DirtyRead;
                }
                reads.push((e.tx, e.key, i));
            }
            _ => {}
        }
    }
    // non-repeatable: two reads same tx/key with intervening write from other committed
    for (tx, key, i1) in &reads {
        for (tx2, key2, i2) in &reads {
            if tx == tx2 && key == key2 && i1 < i2 {
                let intervening_write = events[*i1..=*i2].iter().any(|e| e.op == "w" && e.key == *key && e.tx != *tx);
                if intervening_write {
                    return match level {
                        Level::ReadCommitted => Anomaly::NonRepeatable, // RC allows
                        Level::RepeatableRead => Anomaly::NonRepeatable, // detect; policy forbids
                    };
                }
            }
        }
    }
    Anomaly::None
}

pub fn forbidden(level: Level, a: Anomaly) -> bool {
    match (level, a) {
        (_, Anomaly::DirtyRead) => true,
        (Level::RepeatableRead, Anomaly::NonRepeatable) => true,
        (Level::RepeatableRead, Anomaly::Phantom) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_read() {
        let h = [
            HistoryEvent { op: "w", key: "x", tx: 1 },
            HistoryEvent { op: "r", key: "x", tx: 2 },
        ];
        assert_eq!(classify(Level::ReadCommitted, &h), Anomaly::DirtyRead);
        assert!(forbidden(Level::ReadCommitted, Anomaly::DirtyRead));
    }

    #[test]
    fn non_repeatable_rr_forbidden() {
        let h = [
            HistoryEvent { op: "r", key: "x", tx: 1 },
            HistoryEvent { op: "w", key: "x", tx: 2 },
            HistoryEvent { op: "c", key: "", tx: 2 },
            HistoryEvent { op: "r", key: "x", tx: 1 },
        ];
        let a = classify(Level::RepeatableRead, &h);
        assert_eq!(a, Anomaly::NonRepeatable);
        assert!(forbidden(Level::RepeatableRead, a));
        assert!(!forbidden(Level::ReadCommitted, a));
    }
}
