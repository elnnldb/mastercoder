//! Lab 12-02 — Require valid APDU before send
//! Failure modes: invalid-apdu · transport-not-ready · empty-payload · send-denied

use crate::lab_12_01_transport_select::{ReadyFlags, Transport, parse_transport, transport_ready};

pub fn validate_capdu_header(apdu: &[u8]) -> Result<(), &'static str> {
    if apdu.is_empty() {
        return Err("empty-payload");
    }
    if apdu.len() < 4 {
        return Err("invalid-apdu");
    }
    // Case 3/4 Lc check when present
    if apdu.len() > 5 {
        let lc = apdu[4] as usize;
        if lc == 0 {
            return Err("invalid-apdu");
        }
        if apdu.len() < 5 + lc {
            return Err("invalid-apdu");
        }
    }
    Ok(())
}

pub fn send_gate(transport: &str, apdu: &[u8], flags: ReadyFlags) -> Result<Transport, &'static str> {
    let t = parse_transport(transport)?;
    transport_ready(t, flags)?;
    validate_capdu_header(apdu)?;
    Ok(t)
}

pub fn delivery_checklist(f: ReadyFlags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.ethics {
        m.push("ethics");
    }
    if !f.apdu_codec {
        m.push("apdu_codec");
    }
    if !f.atr_ok {
        m.push("atr_ok");
    }
    if !f.t1_lrc {
        m.push("t1_lrc");
    }
    if !f.swp_len {
        m.push("swp_len");
    }
    if !f.spi_overrun_gate {
        m.push("spi_overrun_gate");
    }
    m
}

pub fn all_ready(f: ReadyFlags) -> bool {
    delivery_checklist(f).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> ReadyFlags {
        ReadyFlags {
            atr_ok: true,
            apdu_codec: true,
            t1_lrc: true,
            swp_len: true,
            spi_overrun_gate: true,
            ethics: true,
        }
    }

    #[test]
    fn send_ok() {
        let apdu = [0x00, 0xA4, 0x04, 0x00, 0x02, 0xA0, 0x00, 0x00];
        assert_eq!(send_gate("iso", &apdu, full()).unwrap(), Transport::Iso7816);
        assert!(all_ready(full()));
    }

    #[test]
    fn deny() {
        assert_eq!(send_gate("iso", &[], full()), Err("empty-payload"));
        assert_eq!(send_gate("iso", &[0x00, 0xA4], full()), Err("invalid-apdu"));
        assert_eq!(
            send_gate("spi", &[0x00, 0xA4, 0x04, 0x00], ReadyFlags {
                ethics: true,
                apdu_codec: true,
                ..Default::default()
            }),
            Err("spi-not-ready")
        );
        assert!(!delivery_checklist(ReadyFlags::default()).is_empty());
    }
}
