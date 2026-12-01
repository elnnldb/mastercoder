//! Lab 11-01 — LDAP message header (RFC 4511)
//!
//! **WHY:** Message ID and protocol op tag must precede bind/search decode.
//! **HARD MODE:** Wipe; rebuild `parse_ldap_message_header`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LdapMsgHdr {
    pub message_id: i32,
    pub protocol_op: u8,
}

pub const LDAP_BIND_REQUEST: u8 = 0x60;
pub const LDAP_SEARCH_REQUEST: u8 = 0x63;

pub fn parse_ldap_message_header(ber: &[u8]) -> Result<LdapMsgHdr, &'static str> {
    if ber.len() < 4 {
        return Err("short");
    }
    if ber[0] != 0x30 {
        return Err("not-sequence");
    }
    if ber.len() < 6 {
        return Err("truncated");
    }
    if ber[2] != 0x02 {
        return Err("missing-msgid");
    }
    let id_len = ber[3] as usize;
    if 4 + id_len > ber.len() {
        return Err("truncated-msgid");
    }
    let message_id = ber[4] as i32;
    let protocol_op = ber[4 + id_len];
    Ok(LdapMsgHdr {
        message_id,
        protocol_op,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_tag() {
        let msg = [0x30, 0x0c, 0x02, 0x01, 0x01, LDAP_BIND_REQUEST, 0x07, 0, 0, 0, 0, 0, 0, 0];
        let h = parse_ldap_message_header(&msg).unwrap();
        assert_eq!(h.protocol_op, LDAP_BIND_REQUEST);
    }
}
