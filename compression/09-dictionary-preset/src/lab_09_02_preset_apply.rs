//! Lab 09-02 — Seed a window with a preset dictionary before matching

pub fn seed_window(dict: &[u8], window_cap: usize) -> Vec<u8> {
    if dict.len() <= window_cap {
        dict.to_vec()
    } else {
        dict[dict.len() - window_cap..].to_vec()
    }
}

pub fn window_has_prefix(window: &[u8], prefix: &[u8]) -> bool {
    window.windows(prefix.len()).any(|w| w == prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds() {
        let w = seed_window(b"HTTP/1.1", 32);
        assert!(window_has_prefix(&w, b"HTTP"));
        let w2 = seed_window(&[b'X'; 100], 8);
        assert_eq!(w2.len(), 8);
    }
}
