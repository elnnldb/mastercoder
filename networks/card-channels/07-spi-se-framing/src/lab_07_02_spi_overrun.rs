//! Lab 07-02 — SPI RX buffer overrun gate
//! Failure modes: spi-overrun · cs-not-asserted · lrc-fail

use crate::lab_07_01_spi_txn::{SpiTxn, decode_txn, encode_txn};

pub struct RxBuf {
    pub cap: usize,
}

pub fn accept_into(buf: &RxBuf, claimed_len: usize) -> Result<(), &'static str> {
    if claimed_len > buf.cap {
        Err("spi-overrun")
    } else {
        Ok(())
    }
}

pub fn receive_gated(
    bytes: &[u8],
    with_lrc: bool,
    cs_asserted: bool,
    buf: &RxBuf,
) -> Result<SpiTxn, &'static str> {
    if bytes.len() < 2 {
        return Err("truncated");
    }
    let claimed = bytes[1] as usize;
    accept_into(buf, claimed)?;
    decode_txn(bytes, with_lrc, cs_asserted)
}

pub fn overrun_vector() -> Result<(), &'static str> {
    let txn = SpiTxn {
        cs_asserted: true,
        opcode: 0x10,
        payload: vec![0; 8],
        with_lrc: false,
    };
    let raw = encode_txn(&txn).unwrap();
    let tiny = RxBuf { cap: 4 };
    match receive_gated(&raw, false, true, &tiny) {
        Err("spi-overrun") => Ok(()),
        Ok(_) => Err("missed-overrun"),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrun() {
        assert_eq!(accept_into(&RxBuf { cap: 3 }, 4), Err("spi-overrun"));
        assert!(accept_into(&RxBuf { cap: 8 }, 8).is_ok());
        assert!(overrun_vector().is_ok());
    }

    #[test]
    fn fits() {
        let raw = encode_txn(&SpiTxn {
            cs_asserted: true,
            opcode: 0x22,
            payload: vec![9, 9],
            with_lrc: true,
        })
        .unwrap();
        let t = receive_gated(&raw, true, true, &RxBuf { cap: 16 }).unwrap();
        assert_eq!(t.payload.len(), 2);
        assert_eq!(
            receive_gated(&raw, true, false, &RxBuf { cap: 16 }),
            Err("cs-not-asserted")
        );
    }
}
