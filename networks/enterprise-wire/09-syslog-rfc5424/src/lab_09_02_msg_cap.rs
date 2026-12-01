//! Lab 09-02 — Syslog MSG length cap after VERSION field
//!
//! **WHY:** Gigantic MSG fields exhaust SIEM ingest buffers.
//! **WORKED EXAMPLE:** Scan for SP after version integer then cap tail.
//! **HARD MODE:** Wipe; rebuild `cap_syslog_msg`.

pub fn cap_syslog_msg(packet: &[u8], max_msg: usize) -> Result<(), &'static str> {
    if packet.is_empty() {
        return Err("empty");
    }
    let mut i = 0usize;
    while i < packet.len() && packet[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return Err("missing-version");
    }
    if i >= packet.len() || packet[i] != b' ' {
        return Err("missing-sp-after-version");
    }
    let msg_len = packet.len() - i - 1;
    if msg_len > max_msg {
        return Err("msg-oversize");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        let p = b"1 <134> test msg";
        assert!(cap_syslog_msg(p, 4096).is_ok());
    }

    #[test]
    fn oversize() {
        let p = format!("1 {}", "x".repeat(5000));
        assert_eq!(cap_syslog_msg(p.as_bytes(), 1024), Err("msg-oversize"));
    }
}
