//! Lab 10-02 — Indexed topics ≤3 + data size cap
//!
//! **WHY:** EVM logs allow at most 4 topics (topic0 + ≤3 indexed). Non-indexed
//! data is unbounded in theory but relays often enforce a size cap.
//! **WORKED EXAMPLE:** 3 indexed + data≤max → ok; 4 indexed → TooManyIndexed.
//! **HARD MODE:** Wipe; rebuild LogBuilder with topic/data validation.

use crate::lab_10_01_topic0::{topic0, TopicErr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogErr {
    Topic(TopicErr),
    TooManyIndexed { count: usize },
    DataTooLarge { len: usize, max: usize },
    MissingTopic0,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct LogBuilder {
    topic0: Option<[u8; 32]>,
    indexed: Vec<[u8; 32]>,
    data: Vec<u8>,
    data_max: usize,
}

impl LogBuilder {
    pub fn new(data_max: usize) -> Self {
        Self {
            topic0: None,
            indexed: Vec::new(),
            data: Vec::new(),
            data_max,
        }
    }

    pub fn set_signature(&mut self, sig: &str) -> Result<(), LogErr> {
        self.topic0 = Some(topic0(sig).map_err(LogErr::Topic)?);
        Ok(())
    }

    pub fn push_indexed(&mut self, topic: [u8; 32]) -> Result<(), LogErr> {
        if self.indexed.len() >= 3 {
            return Err(LogErr::TooManyIndexed {
                count: self.indexed.len() + 1,
            });
        }
        self.indexed.push(topic);
        Ok(())
    }

    pub fn set_data(&mut self, data: Vec<u8>) -> Result<(), LogErr> {
        if data.len() > self.data_max {
            return Err(LogErr::DataTooLarge {
                len: data.len(),
                max: self.data_max,
            });
        }
        self.data = data;
        Ok(())
    }

    pub fn build(self) -> Result<LogEntry, LogErr> {
        let t0 = self.topic0.ok_or(LogErr::MissingTopic0)?;
        let mut topics = vec![t0];
        topics.extend(self.indexed);
        Ok(LogEntry {
            topics,
            data: self.data,
        })
    }
}

pub fn data_ok(n: usize, max: usize) -> bool {
    n <= max
}

pub fn indexed_count_ok(n: usize) -> bool {
    n <= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_log_within_caps() {
        let mut b = LogBuilder::new(64);
        b.set_signature("Transfer(address,address,uint256)").unwrap();
        b.push_indexed([1u8; 32]).unwrap();
        b.push_indexed([2u8; 32]).unwrap();
        b.set_data(vec![0u8; 32]).unwrap();
        let log = b.build().unwrap();
        assert_eq!(log.topics.len(), 3);
        assert!(data_ok(log.data.len(), 64));
        assert!(indexed_count_ok(2));
    }

    #[test]
    fn rejects_too_many_indexed_and_big_data() {
        let mut b = LogBuilder::new(8);
        b.set_signature("X()").unwrap();
        for i in 0..3 {
            b.push_indexed([i; 32]).unwrap();
        }
        assert!(matches!(
            b.push_indexed([9; 32]),
            Err(LogErr::TooManyIndexed { .. })
        ));
        assert!(matches!(
            b.set_data(vec![0u8; 9]),
            Err(LogErr::DataTooLarge { .. })
        ));
        assert!(!data_ok(100, 32));
        assert!(!indexed_count_ok(4));
    }
}
