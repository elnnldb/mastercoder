//! Lab 07-01 — jitter reorder
//!
//! **WHY:** Jitter buffer reorders packets by sequence.
//! **WORKED EXAMPLE:** Insert and pop in seq order.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub seq: u16,
    pub payload: String,
}

#[derive(Debug, Default)]
pub struct JitterBuffer {
    pub packets: Vec<Packet>,
}

pub fn insert(buf: &mut JitterBuffer, p: Packet) {
    buf.packets.push(p);
    buf.packets.sort_by_key(|x| x.seq);
}

pub fn ordered_seqs(buf: &JitterBuffer) -> Vec<u16> {
    buf.packets.iter().map(|p| p.seq).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorders() {
        let mut b = JitterBuffer::default();
        insert(&mut b, Packet { seq: 3, payload: "c".into() });
        insert(&mut b, Packet { seq: 1, payload: "a".into() });
        insert(&mut b, Packet { seq: 2, payload: "b".into() });
        assert_eq!(ordered_seqs(&b), vec![1, 2, 3]);
    }
}

