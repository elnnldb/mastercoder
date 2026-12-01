//! Lab 02-02 — Message / line size caps (fail-closed)
//!
//! **WHY:** Unbounded DATA is a DoS vector; parsers must enforce caps.
//! **WORKED EXAMPLE:** Reject oversize message or overlong line.
//! **HARD MODE:** Wipe; rebuild defensive caps.

pub const MAX_MESSAGE_BYTES: usize = 1024;
pub const MAX_LINE_BYTES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapError {
    MessageTooLarge,
    LineTooLong,
}

pub fn validate_message(body: &str) -> Result<(), CapError> {
    if body.len() > MAX_MESSAGE_BYTES {
        return Err(CapError::MessageTooLarge);
    }
    for line in body.split('\n') {
        // include possible trailing \r in length budget
        if line.len() > MAX_LINE_BYTES {
            return Err(CapError::LineTooLong);
        }
    }
    Ok(())
}

pub fn accept_chunk(accepted: usize, chunk: &[u8]) -> Result<usize, CapError> {
    let next = accepted.saturating_add(chunk.len());
    if next > MAX_MESSAGE_BYTES {
        Err(CapError::MessageTooLarge)
    } else {
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_small() {
        assert!(validate_message("Subject: hi\r\n\r\nok\r\n").is_ok());
    }

    #[test]
    fn rejects_overlong_line() {
        let line = "x".repeat(MAX_LINE_BYTES + 1);
        assert_eq!(validate_message(&line), Err(CapError::LineTooLong));
    }

    #[test]
    fn rejects_oversize_message() {
        let body = "a".repeat(MAX_MESSAGE_BYTES + 1);
        assert_eq!(validate_message(&body), Err(CapError::MessageTooLarge));
        assert_eq!(
            accept_chunk(MAX_MESSAGE_BYTES - 1, b"xx"),
            Err(CapError::MessageTooLarge)
        );
    }
}
