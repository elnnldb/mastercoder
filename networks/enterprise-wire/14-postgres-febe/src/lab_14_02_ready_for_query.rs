//! Lab 14-02 — ReadyForQuery transaction status byte
//!
//! **WHY:** Poolers must not return conns in failed txn state to apps.
//! **WORKED EXAMPLE:** Parse `Z` + len + status (`I`/`T`/`E`).
//! **HARD MODE:** Wipe; rebuild `parse_ready_for_query`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PgTxnStatus {
    Idle,
    InTransaction,
    Failed,
}

pub fn parse_ready_for_query(buf: &[u8]) -> Result<PgTxnStatus, &'static str> {
    if buf.len() < 5 {
        return Err("short");
    }
    if buf[0] != b'Z' {
        return Err("bad-tag");
    }
    let len = i32::from_be_bytes([buf[1], buf[2], buf[3], buf[4]]);
    if len != 5 {
        return Err("bad-len");
    }
    if buf.len() < 6 {
        return Err("short-status");
    }
    match buf[5] {
        b'I' => Ok(PgTxnStatus::Idle),
        b'T' => Ok(PgTxnStatus::InTransaction),
        b'E' => Ok(PgTxnStatus::Failed),
        _ => Err("bad-status"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle() {
        let m = [b'Z', 0, 0, 0, 5, b'I'];
        assert_eq!(parse_ready_for_query(&m), Ok(PgTxnStatus::Idle));
    }

    #[test]
    fn failed() {
        let m = [b'Z', 0, 0, 0, 5, b'E'];
        assert_eq!(parse_ready_for_query(&m), Ok(PgTxnStatus::Failed));
    }
}
