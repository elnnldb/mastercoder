//! Policy version rollback gate with confirmation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyVer { pub version: u32, pub checksum: String }

#[derive(Debug)]
pub struct Gate {
    pub current: PolicyVer,
    pub previous: Option<PolicyVer>,
}

impl Gate {
    pub fn commit(&mut self, next: PolicyVer) -> Result<(), &'static str> {
        if next.version <= self.current.version { return Err("version-not-newer"); }
        if next.checksum.is_empty() { return Err("empty-checksum"); }
        self.previous = Some(self.current.clone());
        self.current = next;
        Ok(())
    }

    pub fn rollback(&mut self, confirm_checksum: &str) -> Result<u32, &'static str> {
        let prev = self.previous.as_ref().ok_or("no-previous")?;
        if prev.checksum != confirm_checksum { return Err("checksum-mismatch"); }
        let v = prev.version;
        self.current = prev.clone();
        self.previous = None;
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_rollback() {
        let mut g = Gate { current: PolicyVer { version: 1, checksum: "a".into() }, previous: None };
        g.commit(PolicyVer { version: 2, checksum: "b".into() }).unwrap();
        assert_eq!(g.rollback("a").unwrap(), 1);
        assert_eq!(g.current.version, 1);
    }

    #[test]
    fn mismatch_closed() {
        let mut g = Gate { current: PolicyVer { version: 2, checksum: "b".into() }, previous: Some(PolicyVer { version: 1, checksum: "a".into() }) };
        assert_eq!(g.rollback("nope"), Err("checksum-mismatch"));
    }
}
