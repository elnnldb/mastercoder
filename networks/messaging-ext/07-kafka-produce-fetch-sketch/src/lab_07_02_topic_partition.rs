//! Lab 07-02 — Kafka topic-partition sketch
//!
//! **WHY:** Produce/Fetch target a topic + partition id pair.
//! **WORKED EXAMPLE:** Validate names; encode length-prefixed topic sketch.
//! **HARD MODE:** Wipe; rebuild.

pub const MAX_TOPIC_LEN: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicPartition {
    pub topic: String,
    pub partition: i32,
}

pub fn validate(tp: &TopicPartition) -> bool {
    !tp.topic.is_empty()
        && tp.topic.len() <= MAX_TOPIC_LEN
        && tp.topic.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
        && tp.partition >= 0
}

pub fn encode_topic_len_prefixed(topic: &str) -> Option<Vec<u8>> {
    if topic.len() > MAX_TOPIC_LEN || topic.len() > i16::MAX as usize {
        return None;
    }
    let mut out = Vec::with_capacity(2 + topic.len());
    out.extend_from_slice(&(topic.len() as i16).to_be_bytes());
    out.extend_from_slice(topic.as_bytes());
    Some(out)
}

pub fn parse_topic_len_prefixed(buf: &[u8]) -> Option<(String, usize)> {
    if buf.len() < 2 {
        return None;
    }
    let n = i16::from_be_bytes([buf[0], buf[1]]) as usize;
    if n == 0 || n > MAX_TOPIC_LEN || buf.len() < 2 + n {
        return None;
    }
    let s = std::str::from_utf8(&buf[2..2 + n]).ok()?.to_string();
    Some((s, 2 + n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_encodes() {
        let tp = TopicPartition {
            topic: "orders".into(),
            partition: 2,
        };
        assert!(validate(&tp));
        assert!(!validate(&TopicPartition {
            topic: String::new(),
            partition: 0
        }));
        let enc = encode_topic_len_prefixed("orders").unwrap();
        assert_eq!(&enc[0..2], &[0x00, 0x06]);
        let (t, n) = parse_topic_len_prefixed(&enc).unwrap();
        assert_eq!(t, "orders");
        assert_eq!(n, 8);
    }
}
