//! Lab 09-01 — Adler-32 of dictionary as DICTID (RFC 1950)

pub fn dict_id(dict: &[u8]) -> u32 {
    // reuse Adler-32 locally (same as RFC 1950)
    const MOD: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in dict {
        a = (a + x as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_id() {
        let id = dict_id(b"preset-dict");
        assert_eq!(id, dict_id(b"preset-dict"));
        assert_ne!(id, dict_id(b"other"));
    }
}
