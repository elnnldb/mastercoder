//! Lab 03-02 — Canonical code assignment (RFC 1951 style sketch)
//!
//! Sort symbols by (len, sym); assign consecutive codes per length.

pub fn canonical_codes(lens: &[u8]) -> Vec<Option<u16>> {
    let mut syms: Vec<(u8, usize)> = lens
        .iter()
        .enumerate()
        .filter(|(_, &l)| l > 0)
        .map(|(i, &l)| (l, i))
        .collect();
    syms.sort();
    let mut out = vec![None; lens.len()];
    let mut code: u16 = 0;
    let mut prev_len = 0u8;
    for (len, sym) in syms {
        if prev_len != 0 {
            code <<= (len - prev_len) as u16;
        } else {
            code = 0;
        }
        // when length increases from previous, already shifted; first of new len continues
        if prev_len == len {
            // consecutive
        } else if prev_len != 0 && len > prev_len {
            // already shifted
        }
        out[sym] = Some(code);
        code += 1;
        prev_len = len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assigns_increasing() {
        // lengths: sym0=2, sym1=1, sym2=2
        let lens = [2u8, 1, 2];
        let codes = canonical_codes(&lens);
        assert_eq!(codes[1], Some(0)); // shortest first
        assert!(codes[0].is_some() && codes[2].is_some());
        assert_ne!(codes[0], codes[2]);
    }
}
