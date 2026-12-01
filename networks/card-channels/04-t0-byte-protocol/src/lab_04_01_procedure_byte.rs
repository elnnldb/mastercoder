//! Lab 04-01 — T=0 procedure byte classification
//! Failure modes: unknown-pb · missing-ins · null-flood

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Procedure {
    AckAll,
    AckOne,
    Null,
    StatusHigh(u8),
}

pub fn classify_pb(ins: u8, pb: u8) -> Result<Procedure, &'static str> {
    if pb == 0x60 {
        return Ok(Procedure::Null);
    }
    if pb == ins {
        return Ok(Procedure::AckAll);
    }
    if pb == (!ins) {
        return Ok(Procedure::AckOne);
    }
    // SW1 is typically 6x or 9x
    if (0x60..=0x6F).contains(&pb) || (0x90..=0x9F).contains(&pb) {
        return Ok(Procedure::StatusHigh(pb));
    }
    Err("unknown-pb")
}

pub fn require_ins(ins: Option<u8>) -> Result<u8, &'static str> {
    ins.ok_or("missing-ins")
}

pub fn null_budget(nulls: u32, max: u32) -> Result<(), &'static str> {
    if max == 0 {
        return Err("zero-budget");
    }
    if nulls > max {
        Err("null-flood")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ack_and_null() {
        assert_eq!(classify_pb(0xA4, 0xA4).unwrap(), Procedure::AckAll);
        assert_eq!(classify_pb(0xA4, !0xA4).unwrap(), Procedure::AckOne);
        assert_eq!(classify_pb(0xA4, 0x60).unwrap(), Procedure::Null);
        assert_eq!(classify_pb(0xA4, 0x90).unwrap(), Procedure::StatusHigh(0x90));
        assert_eq!(classify_pb(0xA4, 0x12), Err("unknown-pb"));
    }

    #[test]
    fn budgets() {
        assert!(null_budget(3, 10).is_ok());
        assert_eq!(null_budget(11, 10), Err("null-flood"));
        assert_eq!(require_ins(None), Err("missing-ins"));
        assert_eq!(require_ins(Some(0xB0)).unwrap(), 0xB0);
    }
}
