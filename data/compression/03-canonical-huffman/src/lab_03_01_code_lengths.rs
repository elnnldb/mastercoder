//! Lab 03-01 — Collect bit lengths from a simple length table

/// Given symbol → length, return sorted (sym, len) with len>0.
pub fn nonzero_lengths(lens: &[u8]) -> Vec<(usize, u8)> {
    lens.iter()
        .enumerate()
        .filter(|(_, &l)| l > 0)
        .map(|(i, &l)| (i, l))
        .collect()
}

pub fn bl_count(lens: &[u8], max_bits: u8) -> Vec<u32> {
    let mut c = vec![0u32; (max_bits as usize) + 1];
    for &l in lens {
        if l > 0 && l <= max_bits {
            c[l as usize] += 1;
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let lens = [0u8, 2, 1, 3, 2];
        assert_eq!(nonzero_lengths(&lens), vec![(1, 2), (2, 1), (3, 3), (4, 2)]);
        assert_eq!(bl_count(&lens, 3), vec![0, 1, 2, 1]);
    }
}
