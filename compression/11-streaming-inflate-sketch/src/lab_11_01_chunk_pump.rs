//! Lab 11-01 — Pump stored chunks into an output buffer with cap
//! Teaching stand-in for streaming inflate (identity "codec").

#[derive(Debug, Default)]
pub struct Pump {
    pub out: Vec<u8>,
    pub max_out: usize,
}

impl Pump {
    pub fn new(max_out: usize) -> Self {
        Self {
            out: Vec::new(),
            max_out,
        }
    }

    pub fn push(&mut self, chunk: &[u8]) -> Result<(), &'static str> {
        if self.out.len() + chunk.len() > self.max_out {
            return Err("cap");
        }
        self.out.extend_from_slice(chunk);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pumps() {
        let mut p = Pump::new(5);
        p.push(b"hi").unwrap();
        p.push(b"!!!").unwrap();
        assert_eq!(p.out, b"hi!!!");
        assert!(p.push(b"x").is_err());
    }
}
