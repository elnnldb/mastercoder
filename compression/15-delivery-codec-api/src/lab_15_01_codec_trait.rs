//! Lab 15-01 — Minimal Codec trait with expansion cap

pub trait Codec {
    fn name(&self) -> &'static str;
    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, &'static str>;
    fn decompress(&self, input: &[u8], max_out: usize) -> Result<Vec<u8>, &'static str>;
}

/// Identity codec for API shape testing.
pub struct Identity;

impl Codec for Identity {
    fn name(&self) -> &'static str {
        "identity"
    }

    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, &'static str> {
        Ok(input.to_vec())
    }

    fn decompress(&self, input: &[u8], max_out: usize) -> Result<Vec<u8>, &'static str> {
        if input.len() > max_out {
            return Err("cap");
        }
        Ok(input.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_roundtrip() {
        let c = Identity;
        let x = c.compress(b"api").unwrap();
        assert_eq!(c.decompress(&x, 16).unwrap(), b"api");
        assert!(c.decompress(&x, 1).is_err());
        assert_eq!(c.name(), "identity");
    }
}
