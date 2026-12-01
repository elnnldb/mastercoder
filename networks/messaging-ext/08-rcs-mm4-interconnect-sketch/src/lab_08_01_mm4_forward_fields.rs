//! Lab 08-01 — MM4 forward request fields (data sketch)
//!
//! **WHY:** MM4 interconnect carries MMS between MMSCs as email-shaped fields.
//! **WORKED EXAMPLE:** Required forward fields as a typed record; size caps.
//! **HARD MODE:** Wipe; rebuild — conceptual interconnect, not spam kits.

pub const MAX_SUBJECT: usize = 80;
pub const MAX_CONTENT_REF: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mm4Forward {
    pub message_id: String,
    pub originator: String,
    pub recipient: String,
    pub subject: String,
    pub content_type: String,
    pub content_ref: String,
}

pub fn validate(f: &Mm4Forward) -> bool {
    !f.message_id.is_empty()
        && !f.originator.is_empty()
        && !f.recipient.is_empty()
        && f.subject.len() <= MAX_SUBJECT
        && !f.content_type.is_empty()
        && !f.content_ref.is_empty()
        && f.content_ref.len() <= MAX_CONTENT_REF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_minimal_forward() {
        let f = Mm4Forward {
            message_id: "mm4-1".into(),
            originator: "+15551212".into(),
            recipient: "+447700900".into(),
            subject: "hi".into(),
            content_type: "application/vnd.wap.mms-message".into(),
            content_ref: "cid:part1".into(),
        };
        assert!(validate(&f));
    }

    #[test]
    fn rejects_empty_parties() {
        let f = Mm4Forward {
            message_id: "x".into(),
            originator: String::new(),
            recipient: "a".into(),
            subject: String::new(),
            content_type: "t".into(),
            content_ref: "c".into(),
        };
        assert!(!validate(&f));
    }
}
