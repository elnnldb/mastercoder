//! Lab 05-02 — Payload signature → Proto
//!
//! **WHY:** Port can lie; signatures refine classification.
//! **WORKED EXAMPLE:** "GET "/"POST " → Http; 0x16 0x03 → Tls.
//! **HARD MODE:** Wipe; rebuild `classify_sig`.
//! AUTHORIZED LAB ONLY — defensive; not evasion.

use crate::lab_05_01_port_classify::Proto;

pub fn classify_sig(payload: &[u8]) -> Proto {
    if payload.starts_with(b"GET ")
        || payload.starts_with(b"POST ")
        || payload.starts_with(b"HEAD ")
    {
        return Proto::Http;
    }
    if payload.len() >= 2 && payload[0] == 0x16 && payload[1] == 0x03 {
        return Proto::Tls;
    }
    Proto::Unknown
}

pub fn classify(dst_port: u16, payload: &[u8]) -> Proto {
    let by_sig = classify_sig(payload);
    if by_sig != Proto::Unknown {
        return by_sig;
    }
    crate::lab_05_01_port_classify::classify_port(dst_port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sig_overrides_misleading_port() {
        assert_eq!(classify_sig(b"GET / HTTP/1.1\r\n"), Proto::Http);
        assert_eq!(classify_sig(&[0x16, 0x03, 0x03, 0x00, 0x01]), Proto::Tls);
        // port 443 but cleartext GET → Http by sig
        assert_eq!(classify(443, b"GET / HTTP/1.1\r\n"), Proto::Http);
        assert_eq!(classify(443, &[]), Proto::Tls);
    }
}
