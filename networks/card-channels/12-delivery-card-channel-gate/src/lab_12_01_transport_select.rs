//! Lab 12-01 — Select card-channel transport
//! Failure modes: unknown-transport · empty-transport · unsupported

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Iso7816,
    Swp,
    Spi,
    Uart,
    Gpi,
}

pub fn parse_transport(s: &str) -> Result<Transport, &'static str> {
    match s.trim().to_ascii_lowercase().as_str() {
        "iso" | "iso7816" | "t0" | "t1" => Ok(Transport::Iso7816),
        "swp" => Ok(Transport::Swp),
        "spi" => Ok(Transport::Spi),
        "uart" | "serial" => Ok(Transport::Uart),
        "gpi" | "gpio" | "bitbang" => Ok(Transport::Gpi),
        "" => Err("empty-transport"),
        _ => Err("unknown-transport"),
    }
}

pub fn supports_apdu(t: Transport) -> bool {
    matches!(
        t,
        Transport::Iso7816 | Transport::Spi | Transport::Uart | Transport::Swp
    )
}

pub fn select_for_apdu(s: &str) -> Result<Transport, &'static str> {
    let t = parse_transport(s)?;
    if supports_apdu(t) || t == Transport::Gpi {
        // GPI may clock an underlying SE bus — allowed as transport choice
        Ok(t)
    } else {
        Err("unsupported")
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ReadyFlags {
    pub atr_ok: bool,
    pub apdu_codec: bool,
    pub t1_lrc: bool,
    pub swp_len: bool,
    pub spi_overrun_gate: bool,
    pub ethics: bool,
}

pub fn transport_ready(t: Transport, f: ReadyFlags) -> Result<(), &'static str> {
    if !f.ethics {
        return Err("ethics");
    }
    if !f.apdu_codec {
        return Err("apdu-codec");
    }
    match t {
        Transport::Iso7816 => {
            if !f.atr_ok || !f.t1_lrc {
                return Err("iso-not-ready");
            }
        }
        Transport::Swp => {
            if !f.swp_len {
                return Err("swp-not-ready");
            }
        }
        Transport::Spi => {
            if !f.spi_overrun_gate {
                return Err("spi-not-ready");
            }
        }
        Transport::Uart | Transport::Gpi => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        assert_eq!(parse_transport("SPI").unwrap(), Transport::Spi);
        assert_eq!(parse_transport(""), Err("empty-transport"));
        assert_eq!(parse_transport("firewire"), Err("unknown-transport"));
    }

    #[test]
    fn ready() {
        let f = ReadyFlags {
            atr_ok: true,
            apdu_codec: true,
            t1_lrc: true,
            swp_len: true,
            spi_overrun_gate: true,
            ethics: true,
        };
        assert!(transport_ready(Transport::Iso7816, f).is_ok());
        assert_eq!(
            transport_ready(Transport::Swp, ReadyFlags {
                ethics: true,
                apdu_codec: true,
                ..Default::default()
            }),
            Err("swp-not-ready")
        );
    }
}
