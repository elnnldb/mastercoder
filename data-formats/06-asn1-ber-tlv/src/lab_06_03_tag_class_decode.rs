//! Lab 06-03 — Tag class / constructed / number decode
//!
//! **WHY:** Identifier bits decide universal vs context and primitive vs constructed (X.690).
//! **WORKED EXAMPLE:** `0xA0` → ContextSpecific, constructed, tag 0.
//! **HARD MODE:** Rebuild decode without looking at bit masks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagClass {
    Universal,        // 00
    Application,      // 01
    ContextSpecific,  // 10
    Private,          // 11
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TagInfo {
    pub class: TagClass,
    pub constructed: bool,
    pub number: u8, // low-tag form only (0..=30)
}

/// Decode a single low-tag-form identifier octet.
pub fn decode_identifier(id: u8) -> Result<TagInfo, &'static str> {
    let number = id & 0x1f;
    if number == 0x1f {
        return Err("high-tag form not supported in this lab");
    }
    let class = match id >> 6 {
        0 => TagClass::Universal,
        1 => TagClass::Application,
        2 => TagClass::ContextSpecific,
        _ => TagClass::Private,
    };
    let constructed = (id & 0x20) != 0;
    Ok(TagInfo {
        class,
        constructed,
        number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_universal_primitive() {
        let t = decode_identifier(0x02).unwrap();
        assert_eq!(t.class, TagClass::Universal);
        assert!(!t.constructed);
        assert_eq!(t.number, 2);
    }

    #[test]
    fn sequence_universal_constructed() {
        let t = decode_identifier(0x30).unwrap();
        assert_eq!(t.class, TagClass::Universal);
        assert!(t.constructed);
        assert_eq!(t.number, 16);
    }

    #[test]
    fn context_constructed_zero() {
        let t = decode_identifier(0xA0).unwrap();
        assert_eq!(t.class, TagClass::ContextSpecific);
        assert!(t.constructed);
        assert_eq!(t.number, 0);
    }

    #[test]
    fn private_primitive() {
        let t = decode_identifier(0xC5).unwrap();
        assert_eq!(t.class, TagClass::Private);
        assert!(!t.constructed);
        assert_eq!(t.number, 5);
    }

    #[test]
    fn high_tag_rejected() {
        assert!(decode_identifier(0x1f).is_err());
        assert!(decode_identifier(0x3f).is_err());
    }
}
