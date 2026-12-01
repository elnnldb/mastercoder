//! Conntrack-style NEW→ESTABLISHED admission (host façade).

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FiveTuple {
    pub proto: u8,
    pub src: u32,
    pub sport: u16,
    pub dst: u32,
    pub dport: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtState { New, Established, Invalid }

#[derive(Debug, Default)]
pub struct Conntrack {
    pub table: HashMap<FiveTuple, CtState>,
    pub max: usize,
}

impl Conntrack {
    pub fn new(max: usize) -> Result<Self, &'static str> {
        if max == 0 { return Err("zero-max"); }
        Ok(Self { table: HashMap::new(), max })
    }

    pub fn admit_syn(&mut self, t: FiveTuple, policy_allow_new: bool) -> Result<CtState, &'static str> {
        if !policy_allow_new { return Err("policy-deny-new"); }
        if self.table.len() >= self.max && !self.table.contains_key(&t) {
            return Err("table-full");
        }
        self.table.insert(t, CtState::New);
        Ok(CtState::New)
    }

    pub fn observe_ack(&mut self, t: FiveTuple) -> Result<CtState, &'static str> {
        match self.table.get_mut(&t) {
            Some(s) if *s == CtState::New || *s == CtState::Established => {
                *s = CtState::Established;
                Ok(CtState::Established)
            }
            Some(_) => Err("invalid-state"),
            None => Err("no-conn"), // fail-closed: ACK without NEW
        }
    }

    pub fn lookup(&self, t: &FiveTuple) -> CtState {
        self.table.get(t).copied().unwrap_or(CtState::Invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t() -> FiveTuple { FiveTuple { proto: 6, src: 1, sport: 40000, dst: 2, dport: 443 } }

    #[test]
    fn syn_ack_establish() {
        let mut ct = Conntrack::new(8).unwrap();
        assert_eq!(ct.admit_syn(t(), true).unwrap(), CtState::New);
        assert_eq!(ct.observe_ack(t()).unwrap(), CtState::Established);
        assert_eq!(ct.lookup(&t()), CtState::Established);
    }

    #[test]
    fn ack_without_new_closed() {
        let mut ct = Conntrack::new(8).unwrap();
        assert_eq!(ct.observe_ack(t()), Err("no-conn"));
    }

    #[test]
    fn deny_and_full() {
        let mut ct = Conntrack::new(1).unwrap();
        assert_eq!(ct.admit_syn(t(), false), Err("policy-deny-new"));
        ct.admit_syn(t(), true).unwrap();
        let other = FiveTuple { proto: 6, src: 9, sport: 1, dst: 2, dport: 80 };
        assert_eq!(ct.admit_syn(other, true), Err("table-full"));
    }
}
