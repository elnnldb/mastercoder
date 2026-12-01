//! Lab 12-02 — Require explicit format when sniff is Unknown

use crate::lab_12_01_magic_detect::{sniff, Format};

pub fn resolve(buf: &[u8], hint: Option<Format>) -> Result<Format, &'static str> {
    match sniff(buf) {
        Format::Unknown => match hint {
            Some(Format::Unknown) | None => Err("ambiguous raw"),
            Some(f) => Ok(f),
        },
        f => {
            if let Some(h) = hint {
                if h != f && h != Format::Unknown {
                    return Err("hint conflict");
                }
            }
            Ok(f)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguous_raw() {
        assert!(resolve(&[0x01, 0x02], None).is_err());
        assert_eq!(resolve(&[0x01, 0x02], Some(Format::Unknown)).err(), Some("ambiguous raw"));
        // caller may force "treat as zlib" only via a non-Unknown hint — use Gzip as stand-in forced
        assert_eq!(resolve(&[0x01, 0x02], Some(Format::Gzip)).unwrap(), Format::Gzip);
        assert_eq!(resolve(&[0x1f, 0x8b], Some(Format::Zlib)).err(), Some("hint conflict"));
    }
}
