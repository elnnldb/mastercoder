//! Lab 10-01 — rotation window
//!
//! **WHY:** During rotation, verify with current+previous; seal only with current.
//!
//! **WORKED EXAMPLE:** dual-key verify window.
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone)]
pub struct Keyring {
    pub current: Vec<u8>,
    pub previous: Option<Vec<u8>>,
}

impl Keyring {
    pub fn new(current: Vec<u8>) -> Self {
        Self {
            current,
            previous: None,
        }
    }

    pub fn seal_key(&self) -> &[u8] {
        &self.current
    }

    pub fn verify_keys(&self) -> Vec<&[u8]> {
        let mut keys = vec![self.current.as_slice()];
        if let Some(p) = &self.previous {
            keys.push(p.as_slice());
        }
        keys
    }

    pub fn rotate(&mut self, new_key: Vec<u8>) {
        self.previous = Some(std::mem::replace(&mut self.current, new_key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_keeps_previous() {
        let mut kr = Keyring::new(b"old".to_vec());
        kr.rotate(b"new".to_vec());
        assert_eq!(kr.seal_key(), b"new");
        assert_eq!(kr.verify_keys(), vec![&b"new"[..], &b"old"[..]]);
    }
}
