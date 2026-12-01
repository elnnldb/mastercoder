//! Lab 06-01 — I/O image table
//!
//! **WHY:** PLCs work on an I/O image: sample inputs, compute, write outputs.
//! **WORKED EXAMPLE:** set input bits; read image; write outputs.
//! **HARD MODE:** Wipe; add forced values; teach scan vs interrupt I/O.
//! Defensive/educational PLC sketch only.

pub struct IoImage {
    pub inputs: Vec<bool>,
    pub outputs: Vec<bool>,
}

impl IoImage {
    pub fn new(n_in: usize, n_out: usize) -> Self {
        Self { inputs: vec![false; n_in], outputs: vec![false; n_out] }
    }
    pub fn sample_inputs(&mut self, physical: &[bool]) {
        self.inputs = physical.to_vec();
    }
    pub fn write_outputs(&self) -> Vec<bool> {
        self.outputs.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn io_image() {
        let mut img = IoImage::new(2, 2);
        img.sample_inputs(&[true, false]);
        img.outputs[0] = img.inputs[0];
        assert_eq!(img.write_outputs(), vec![true, false]);
    }
}

