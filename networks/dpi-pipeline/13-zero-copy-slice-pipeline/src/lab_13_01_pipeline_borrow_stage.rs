//! Lab 13-01 — Single stage borrows frame
//!
//! **WHY:** Zero-copy stages avoid cloning every accepted frame.
//! **WORKED EXAMPLE:** `View<'a>` borrows ethertype span from input.
//! **HARD MODE:** Wipe; rebuild `parse_stage`.
//! AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View<'a> {
    pub ethertype: u16,
    pub l3: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageError {
    Truncated,
}

pub fn parse_stage(frame: &[u8]) -> Result<View<'_>, StageError> {
    if frame.len() < 14 {
        return Err(StageError::Truncated);
    }
    let ethertype = u16::from_be_bytes([frame[12], frame[13]]);
    Ok(View {
        ethertype,
        l3: &frame[14..],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_without_copying_payload() {
        let mut frame = vec![0u8; 20];
        frame[12] = 0x08;
        frame[13] = 0x00;
        frame[14] = 0x45;
        let v = parse_stage(&frame).unwrap();
        assert_eq!(v.ethertype, 0x0800);
        assert_eq!(v.l3[0], 0x45);
        // same address space: l3 points into frame
        assert_eq!(v.l3.as_ptr(), frame[14..].as_ptr());
    }
}
