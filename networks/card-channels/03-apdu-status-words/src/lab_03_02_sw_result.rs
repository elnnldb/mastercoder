//! Lab 03-02 — Map status words to Result
//! Failure modes: file-not-found · security-not-satisfied · more-data · unknown-sw

use crate::lab_03_01_sw_catalog::{
    StatusWord, SwClass, classify, name, parse_tail, SW_FILE_NOT_FOUND, SW_OK,
    SW_SECURITY_NOT_SATISFIED,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RapduOk {
    pub data: Vec<u8>,
    pub more: Option<u8>,
}

pub fn sw_to_result(data: Vec<u8>, sw: StatusWord) -> Result<RapduOk, &'static str> {
    match classify(sw) {
        SwClass::Ok => Ok(RapduOk { data, more: None }),
        SwClass::MoreData => Ok(RapduOk {
            data,
            more: Some(sw.sw2),
        }),
        SwClass::Warning => Err("warning-sw"),
        SwClass::Error => match sw.as_u16() {
            SW_FILE_NOT_FOUND => Err("file-not-found"),
            SW_SECURITY_NOT_SATISFIED => Err("security-not-satisfied"),
            _ => Err(name(sw)),
        },
    }
}

pub fn interpret_rapdu(rapdu: &[u8]) -> Result<RapduOk, &'static str> {
    let (data, sw) = parse_tail(rapdu)?;
    sw_to_result(data, sw)
}

pub fn require_ok(rapdu: &[u8]) -> Result<Vec<u8>, &'static str> {
    let r = interpret_rapdu(rapdu)?;
    if r.more.is_some() {
        return Err("more-data");
    }
    Ok(r.data)
}

pub fn is_success_or_more(sw: StatusWord) -> bool {
    matches!(classify(sw), SwClass::Ok | SwClass::MoreData)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_and_more() {
        let r = interpret_rapdu(&[0x01, 0x02, 0x90, 0x00]).unwrap();
        assert_eq!(r.data, vec![0x01, 0x02]);
        assert!(r.more.is_none());
        let m = interpret_rapdu(&[0x61, 0x05]).unwrap();
        assert_eq!(m.more, Some(0x05));
        assert_eq!(require_ok(&[0x61, 0x05]), Err("more-data"));
        assert!(require_ok(&[0x90, 0x00]).unwrap().is_empty());
    }

    #[test]
    fn named_errors() {
        assert_eq!(interpret_rapdu(&[0x6A, 0x82]), Err("file-not-found"));
        assert_eq!(interpret_rapdu(&[0x69, 0x82]), Err("security-not-satisfied"));
        assert_eq!(interpret_rapdu(&[0x6D, 0x00]), Err("ins-not-supported"));
        assert!(is_success_or_more(StatusWord::from_u16(SW_OK)));
        assert!(!is_success_or_more(StatusWord::from_u16(SW_FILE_NOT_FOUND)));
    }
}
