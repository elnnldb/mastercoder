//! Lab 08-02 — Presence bitmap notes for OER/PER OPTIONAL
//!
//! **WHY:** OER/PER do not tag every OPTIONAL; a preamble bit-map marks presence.
//! Cross-link: data-formats 19 (OER) / 20 (PER).
//! **WORKED EXAMPLE:** 3 OPTIONAL fields → bitmap width 3; bits mark which are present.
//! **HARD MODE:** Rebuild bitmap_width + bit index assignment (declaration order).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub optional: bool,
}

/// Number of bits in the OPTIONAL presence preamble.
pub fn bitmap_width(fields: &[Field]) -> usize {
    fields.iter().filter(|f| f.optional).count()
}

/// Map optional field name → bit index (0 = MSB of first optional in declaration order).
pub fn bit_index(fields: &[Field], name: &str) -> Option<usize> {
    let mut i = 0usize;
    for f in fields {
        if f.optional {
            if f.name == name {
                return Some(i);
            }
            i += 1;
        }
    }
    None
}

pub fn presence_byte(fields: &[Field], present: &[&str]) -> u8 {
    // teaching: pack up to 8 optional bits into one byte, MSB-first
    let mut byte = 0u8;
    let width = bitmap_width(fields);
    assert!(width <= 8, "teaching lab packs ≤8 OPTIONAL bits");
    for name in present {
        if let Some(idx) = bit_index(fields, name) {
            let shift = 7 - idx;
            byte |= 1u8 << shift;
        }
    }
    byte
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Field> {
        vec![
            Field { name: "a".into(), optional: false },
            Field { name: "b".into(), optional: true },
            Field { name: "c".into(), optional: true },
            Field { name: "d".into(), optional: true },
        ]
    }

    #[test]
    fn width_and_indices() {
        let f = sample();
        assert_eq!(bitmap_width(&f), 3);
        assert_eq!(bit_index(&f, "b"), Some(0));
        assert_eq!(bit_index(&f, "c"), Some(1));
        assert_eq!(bit_index(&f, "a"), None);
    }

    #[test]
    fn presence_byte_msb() {
        let f = sample();
        // b and d present → bits 0 and 2 set → 0b1010_0000
        assert_eq!(presence_byte(&f, &["b", "d"]), 0b1010_0000);
    }
}
