//! Lab 09-02 — FIX required tags validate
//!
//! **WHY:** Session/app messages need BeginString(8), MsgType(35), BodyLength(9), etc.
//! **WORKED EXAMPLE:** Require 8/35/49/56 present; MsgType D needs 11.
//! **HARD MODE:** Wipe; rebuild.

use crate::lab_09_01_soh_parse::{field, FixField};

pub fn has_session_tags(fields: &[FixField]) -> bool {
    field(fields, 8).is_some()
        && field(fields, 35).is_some()
        && field(fields, 49).is_some()
        && field(fields, 56).is_some()
}

pub fn validate_msg(fields: &[FixField]) -> bool {
    if !has_session_tags(fields) {
        return false;
    }
    match field(fields, 35) {
        Some("D") => field(fields, 11).is_some(), // ClOrdID
        Some("0") | Some("1") | Some("2") | Some("3") | Some("4") | Some("5") => true,
        Some(_) => true, // other types: session tags enough for sketch
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_09_01_soh_parse::{from_pipe, parse_fix};

    #[test]
    fn new_order_requires_clordid() {
        let ok = parse_fix(&from_pipe("8=FIX.4.2|35=D|49=S|56=T|11=1|")).unwrap();
        assert!(validate_msg(&ok));
        let bad = parse_fix(&from_pipe("8=FIX.4.2|35=D|49=S|56=T|")).unwrap();
        assert!(!validate_msg(&bad));
    }

    #[test]
    fn heartbeat_ok() {
        let hb = parse_fix(&from_pipe("8=FIX.4.2|35=0|49=S|56=T|")).unwrap();
        assert!(validate_msg(&hb));
    }
}
