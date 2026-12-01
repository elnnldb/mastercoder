//! Lab 04-02 — Parse receipt short_message text
//!
//! **WHY:** Many SMSCs encode DLR as `id:... stat:... err:...` text.
//! **WORKED EXAMPLE:** Tokenize key:value pairs from receipt body.
//! **HARD MODE:** Wipe; rebuild parser.

use crate::lab_04_01_dlr_fields::DlrFields;

pub fn parse_receipt_text(text: &str) -> Option<DlrFields> {
    let mut id = None;
    let mut stat = None;
    let mut err = None;
    for tok in text.split_whitespace() {
        if let Some((k, v)) = tok.split_once(':') {
            match k {
                "id" => id = Some(v.to_string()),
                "stat" => stat = Some(v.to_string()),
                "err" => err = Some(v.to_string()),
                _ => {}
            }
        }
    }
    Some(DlrFields {
        id: id?,
        stat: stat?,
        err: err.unwrap_or_else(|| "000".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_classic_receipt() {
        let t = "id:ABC123 sub:001 dlvrd:001 submit date:2401010000 done date:2401010001 stat:DELIVRD err:000 text:";
        let d = parse_receipt_text(t).unwrap();
        assert_eq!(d.id, "ABC123");
        assert_eq!(d.stat, "DELIVRD");
        assert_eq!(d.err, "000");
    }

    #[test]
    fn missing_id_fails() {
        assert!(parse_receipt_text("stat:DELIVRD err:000").is_none());
    }
}
