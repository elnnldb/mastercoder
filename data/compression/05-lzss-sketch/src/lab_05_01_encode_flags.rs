//! Lab 05-01 — LZSS-like: 0=literal byte, 1=(dist:u16,len:u8)

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LzssTok {
    Lit(u8),
    Ref { dist: u16, len: u8 },
}

pub fn encode(toks: &[LzssTok]) -> Vec<u8> {
    let mut out = Vec::new();
    for t in toks {
        match *t {
            LzssTok::Lit(b) => {
                out.push(0);
                out.push(b);
            }
            LzssTok::Ref { dist, len } => {
                out.push(1);
                out.push((dist >> 8) as u8);
                out.push((dist & 0xff) as u8);
                out.push(len);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes() {
        let toks = vec![LzssTok::Lit(b'A'), LzssTok::Ref { dist: 3, len: 4 }];
        assert_eq!(encode(&toks), vec![0, b'A', 1, 0, 3, 4]);
    }
}
