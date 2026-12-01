//! RTP seq reorder / late-drop + NACK gap detect.

#[derive(Debug, Default)]
pub struct JitterBuf {
    pub last_seq: Option<u16>,
    pub late_drops: u32,
    pub gaps: Vec<u16>,
}

impl JitterBuf {
    pub fn push(&mut self, seq: u16, max_late: u16) -> Result<(), &'static str> {
        match self.last_seq {
            None => { self.last_seq = Some(seq); Ok(()) }
            Some(prev) => {
                let delta = seq.wrapping_sub(prev);
                if delta == 0 { return Err("dup"); }
                if delta > 0x8000 {
                    // behind
                    let late = prev.wrapping_sub(seq);
                    if late > max_late { self.late_drops += 1; return Err("late-drop"); }
                    return Ok(());
                }
                if delta > 1 {
                    for g in 1..delta { self.gaps.push(prev.wrapping_add(g)); }
                }
                self.last_seq = Some(seq);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reorder_gap_late() {
        let mut j = JitterBuf::default();
        j.push(10, 5).unwrap();
        j.push(12, 5).unwrap();
        assert_eq!(j.gaps, vec![11]);
        assert_eq!(j.push(1, 5), Err("late-drop"));
    }
}
