//! Dual-read rotation window + break-glass audit + zeroize flag.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRing {
    pub current: String,
    pub previous: Option<String>,
    pub break_glass_used: bool,
    pub zeroized: bool,
}

impl KeyRing {
    pub fn rotate(&mut self, next: &str) -> Result<(), &'static str> {
        if self.zeroized { return Err("zeroized"); }
        if next.is_empty() { return Err("empty-key"); }
        if next == self.current { return Err("same-key"); }
        self.previous = Some(self.current.clone());
        self.current = next.into();
        Ok(())
    }
    pub fn decrypt_key_id(&self, kid: &str) -> Result<&str, &'static str> {
        if self.zeroized { return Err("zeroized"); }
        if kid == self.current { return Ok(&self.current); }
        if self.previous.as_deref() == Some(kid) {
            return Ok(self.previous.as_deref().unwrap());
        }
        Err("unknown-kid")
    }
    pub fn break_glass(&mut self, audit_ok: bool) -> Result<(), &'static str> {
        if !audit_ok { return Err("audit-required"); }
        self.break_glass_used = true;
        Ok(())
    }
    pub fn zeroize(&mut self) {
        self.current.clear();
        self.previous = None;
        self.zeroized = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dual_read_and_zeroize() {
        let mut r = KeyRing { current: "k1".into(), previous: None, break_glass_used: false, zeroized: false };
        r.rotate("k2").unwrap();
        assert!(r.decrypt_key_id("k1").is_ok());
        assert!(r.decrypt_key_id("k2").is_ok());
        r.zeroize();
        assert_eq!(r.decrypt_key_id("k2"), Err("zeroized"));
    }
}
