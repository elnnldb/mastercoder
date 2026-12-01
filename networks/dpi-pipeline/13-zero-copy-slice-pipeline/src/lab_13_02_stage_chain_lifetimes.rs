//! Lab 13-02 — Chained borrow stages
//!
//! **WHY:** Pipeline composition must keep a single lifetime to the capture buf.
//! **WORKED EXAMPLE:** parse → classify using borrowed l3.
//! **HARD MODE:** Wipe; rebuild `run_pipeline`.
//! AUTHORIZED LAB ONLY.

use crate::lab_13_01_pipeline_borrow_stage::{parse_stage, StageError, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Ipv4Tcp,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classified<'a> {
    pub view: View<'a>,
    pub class: Class,
}

pub fn classify_stage<'a>(view: View<'a>) -> Classified<'a> {
    let class = if view.ethertype == 0x0800 && !view.l3.is_empty() && view.l3[0] >> 4 == 4 {
        if view.l3.len() > 9 && view.l3[9] == 6 {
            Class::Ipv4Tcp
        } else {
            Class::Other
        }
    } else {
        Class::Other
    };
    Classified { view, class }
}

pub fn run_pipeline(frame: &[u8]) -> Result<Classified<'_>, StageError> {
    let v = parse_stage(frame)?;
    Ok(classify_stage(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_borrows() {
        let mut frame = vec![0u8; 34];
        frame[12] = 0x08;
        frame[13] = 0x00;
        frame[14] = 0x45;
        frame[23] = 6; // protocol TCP at offset 14+9
        let c = run_pipeline(&frame).unwrap();
        assert_eq!(c.class, Class::Ipv4Tcp);
        assert_eq!(c.view.l3.as_ptr(), frame[14..].as_ptr());
    }
}
