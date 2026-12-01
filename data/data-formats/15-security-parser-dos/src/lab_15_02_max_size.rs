//! Lab 15-02 — Max message size
//!
//! **WHY:** Claimed sizes can OOM parsers — enforce caps early.
//! **WORKED EXAMPLE:** claimed len > max → TooLarge before alloc.
//! **HARD MODE:** Rebuild pre-alloc gate. Defensive only.

#[derive(Debug, PartialEq, Eq)]
pub enum SizeError { Truncated, TooLarge }

pub fn prepare_buffer(header: &[u8], max: usize) -> Result<usize, SizeError> {
    if header.len() < 4 { return Err(SizeError::Truncated); }
    let len = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
    if len > max { return Err(SizeError::TooLarge); }
    Ok(len)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cap() {
        assert_eq!(prepare_buffer(&[0,0,0,10], 16).unwrap(), 10);
        assert_eq!(prepare_buffer(&[0xff,0xff,0xff,0xff], 1024), Err(SizeError::TooLarge));
    }
}
