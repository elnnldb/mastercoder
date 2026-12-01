//! Lab 00-01 — Channel purpose matrix (ISO / SWP / SPI / UART / GPI)
//! Failure modes: wrong-purpose · empty-purpose · unknown-channel

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Iso7816,
    Swp,
    Spi,
    Uart,
    Gpi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    ContactCardApdu,
    UiccClfLink,
    HostSeBus,
    SerialAtpdu,
    BitBangCsTiming,
}

pub fn allowed(channel: Channel, purpose: Purpose) -> Result<(), &'static str> {
    match (channel, purpose) {
        (Channel::Iso7816, Purpose::ContactCardApdu) => Ok(()),
        (Channel::Swp, Purpose::UiccClfLink) => Ok(()),
        (Channel::Spi, Purpose::HostSeBus) => Ok(()),
        (Channel::Uart, Purpose::SerialAtpdu) => Ok(()),
        (Channel::Gpi, Purpose::BitBangCsTiming) => Ok(()),
        (Channel::Iso7816, _) => Err("iso-wrong-purpose"),
        (Channel::Swp, _) => Err("swp-wrong-purpose"),
        (Channel::Spi, _) => Err("spi-wrong-purpose"),
        (Channel::Uart, _) => Err("uart-wrong-purpose"),
        (Channel::Gpi, _) => Err("gpi-wrong-purpose"),
    }
}

pub fn parse_channel(s: &str) -> Result<Channel, &'static str> {
    match s.trim().to_ascii_lowercase().as_str() {
        "iso" | "iso7816" | "7816" => Ok(Channel::Iso7816),
        "swp" => Ok(Channel::Swp),
        "spi" => Ok(Channel::Spi),
        "uart" | "serial" => Ok(Channel::Uart),
        "gpi" | "gpio" => Ok(Channel::Gpi),
        "" => Err("empty-channel"),
        _ => Err("unknown-channel"),
    }
}

pub fn parse_purpose(s: &str) -> Result<Purpose, &'static str> {
    match s.trim().to_ascii_lowercase().as_str() {
        "contact-apdu" | "apdu" => Ok(Purpose::ContactCardApdu),
        "uicc-clf" | "swp-link" => Ok(Purpose::UiccClfLink),
        "host-se" | "se-bus" => Ok(Purpose::HostSeBus),
        "atpdu" | "serial-apdu" => Ok(Purpose::SerialAtpdu),
        "bitbang" | "cs-timing" => Ok(Purpose::BitBangCsTiming),
        "" => Err("empty-purpose"),
        _ => Err("unknown-purpose"),
    }
}

pub fn describe(channel: Channel) -> &'static str {
    match channel {
        Channel::Iso7816 => "contact-card-electrical+transport",
        Channel::Swp => "single-wire-protocol-uicc-clf",
        Channel::Spi => "host-se-synchronous-bus",
        Channel::Uart => "async-serial-length-prefixed-apdu",
        Channel::Gpi => "gpio-chip-select-and-bit-timing",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_ok() {
        assert!(allowed(Channel::Iso7816, Purpose::ContactCardApdu).is_ok());
        assert!(allowed(Channel::Swp, Purpose::UiccClfLink).is_ok());
        assert!(allowed(Channel::Spi, Purpose::HostSeBus).is_ok());
        assert!(allowed(Channel::Uart, Purpose::SerialAtpdu).is_ok());
        assert!(allowed(Channel::Gpi, Purpose::BitBangCsTiming).is_ok());
    }

    #[test]
    fn wrong_purpose_fails() {
        assert_eq!(allowed(Channel::Swp, Purpose::HostSeBus), Err("swp-wrong-purpose"));
        assert_eq!(allowed(Channel::Gpi, Purpose::ContactCardApdu), Err("gpi-wrong-purpose"));
        assert_eq!(allowed(Channel::Iso7816, Purpose::SerialAtpdu), Err("iso-wrong-purpose"));
    }

    #[test]
    fn parse_and_describe() {
        assert_eq!(parse_channel("SPI").unwrap(), Channel::Spi);
        assert_eq!(parse_channel(""), Err("empty-channel"));
        assert_eq!(parse_purpose(""), Err("empty-purpose"));
        assert_eq!(describe(Channel::Swp), "single-wire-protocol-uicc-clf");
    }
}
