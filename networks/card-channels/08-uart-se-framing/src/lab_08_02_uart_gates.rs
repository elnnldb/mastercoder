//! Lab 08-02 — UART framing / baud error flags as gates
//! Failure modes: framing-error · parity-error · baud-mismatch

use crate::lab_08_01_atpdu::{Atpdu, decode_atpdu};

#[derive(Debug, Clone, Copy, Default)]
pub struct UartFlags {
    pub framing_error: bool,
    pub parity_error: bool,
    pub baud_mismatch: bool,
}

pub fn link_ok(flags: UartFlags) -> Result<(), &'static str> {
    if flags.framing_error {
        return Err("framing-error");
    }
    if flags.parity_error {
        return Err("parity-error");
    }
    if flags.baud_mismatch {
        return Err("baud-mismatch");
    }
    Ok(())
}

pub fn receive_atpdu(bytes: &[u8], flags: UartFlags) -> Result<Atpdu, &'static str> {
    link_ok(flags)?;
    decode_atpdu(bytes)
}

pub fn expected_baud(configured: u32, measured: u32, tol_ppm: u32) -> Result<(), &'static str> {
    if configured == 0 {
        return Err("baud-mismatch");
    }
    let diff = configured.abs_diff(measured);
    let tol = (configured as u64 * tol_ppm as u64) / 1_000_000;
    if diff as u64 > tol {
        Err("baud-mismatch")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates() {
        assert!(link_ok(UartFlags::default()).is_ok());
        assert_eq!(
            link_ok(UartFlags {
                framing_error: true,
                ..Default::default()
            }),
            Err("framing-error")
        );
        assert_eq!(
            receive_atpdu(
                &[0x00, 0x01, 0xAA],
                UartFlags {
                    parity_error: true,
                    ..Default::default()
                }
            ),
            Err("parity-error")
        );
    }

    #[test]
    fn baud_tol() {
        assert!(expected_baud(115200, 115200, 20000).is_ok());
        assert_eq!(expected_baud(115200, 9600, 20000), Err("baud-mismatch"));
        let raw = [0x00u8, 0x02, 0x00, 0xB0];
        assert!(receive_atpdu(&raw, UartFlags::default()).is_ok());
    }
}
