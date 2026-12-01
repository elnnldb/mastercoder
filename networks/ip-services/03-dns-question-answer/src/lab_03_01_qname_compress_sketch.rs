//! Lab 03-01 — QNAME + compression pointer sketch
//!
//! **WHY:** Labels are length-prefixed; 0xC0xx is a compression pointer.
//! **WORKED EXAMPLE:** Decode uncompressed name + detect pointer.
//! **HARD MODE:** Wipe; rebuild label walk + pointer gate.
//! DEFENSIVE — max label/name caps; no amplification.

const MAX_LABEL: usize = 63;
const MAX_NAME: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QnameEvent {
    Label(String),
    Pointer(u16),
    End,
}

/// Walk QNAME starting at `offset`. Returns (events, bytes_consumed_from_offset).
/// Pointers consume 2 bytes and stop the walk (sketch — no full expand).
pub fn walk_qname(msg: &[u8], offset: usize) -> Option<(Vec<QnameEvent>, usize)> {
    let mut i = offset;
    let mut events = Vec::new();
    let mut name_len = 0usize;
    loop {
        if i >= msg.len() {
            return None;
        }
        let len = msg[i];
        if len == 0 {
            events.push(QnameEvent::End);
            return Some((events, i + 1 - offset));
        }
        if (len & 0xC0) == 0xC0 {
            if i + 1 >= msg.len() {
                return None;
            }
            let ptr = (((len as u16) & 0x3F) << 8) | (msg[i + 1] as u16);
            events.push(QnameEvent::Pointer(ptr));
            return Some((events, i + 2 - offset));
        }
        if (len & 0xC0) != 0 {
            return None; // reserved
        }
        let l = len as usize;
        if l > MAX_LABEL || i + 1 + l > msg.len() {
            return None;
        }
        name_len += l + 1;
        if name_len > MAX_NAME {
            return None;
        }
        let s = std::str::from_utf8(&msg[i + 1..i + 1 + l]).ok()?.to_string();
        events.push(QnameEvent::Label(s));
        i += 1 + l;
    }
}

pub fn encode_qname(labels: &[&str]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut total = 0usize;
    for lab in labels {
        if lab.len() > MAX_LABEL || lab.is_empty() {
            return None;
        }
        total += lab.len() + 1;
        if total > MAX_NAME {
            return None;
        }
        out.push(lab.len() as u8);
        out.extend_from_slice(lab.as_bytes());
    }
    out.push(0);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_www_example_com() {
        let q = encode_qname(&["www", "example", "com"]).unwrap();
        let (ev, n) = walk_qname(&q, 0).unwrap();
        assert_eq!(n, q.len());
        assert_eq!(
            ev,
            vec![
                QnameEvent::Label("www".into()),
                QnameEvent::Label("example".into()),
                QnameEvent::Label("com".into()),
                QnameEvent::End,
            ]
        );
    }

    #[test]
    fn compression_pointer_sketch() {
        // labels then pointer 0xC00C
        let mut msg = encode_qname(&["example", "com"]).unwrap();
        let ptr_off = msg.len();
        msg.extend_from_slice(&[0xC0, 0x0C]);
        let (ev, n) = walk_qname(&msg, ptr_off).unwrap();
        assert_eq!(n, 2);
        assert_eq!(ev, vec![QnameEvent::Pointer(0x000C)]);
    }

    #[test]
    fn oversize_label_fails() {
        let bad = "a".repeat(64);
        assert!(encode_qname(&[&bad]).is_none());
    }
}
