//! Lab 03-02 — A / AAAA RDATA
//!
//! **WHY:** TYPE A is 4 octets; AAAA is 16 — validate rdlength.
//! **WORKED EXAMPLE:** Parse RDATA from goldens; fail-closed on length mismatch.
//! **HARD MODE:** Wipe; rebuild type/rdata gates.
//! DEFENSIVE — structure only.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RrType {
    A = 1,
    Aaaa = 28,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rdata {
    A([u8; 4]),
    Aaaa([u8; 16]),
}

pub fn parse_rdata(typ: u16, rdlength: u16, buf: &[u8]) -> Option<Rdata> {
    let n = rdlength as usize;
    if buf.len() < n {
        return None;
    }
    match typ {
        1 => {
            if n != 4 {
                return None;
            }
            let mut a = [0u8; 4];
            a.copy_from_slice(&buf[..4]);
            Some(Rdata::A(a))
        }
        28 => {
            if n != 16 {
                return None;
            }
            let mut a = [0u8; 16];
            a.copy_from_slice(&buf[..16]);
            Some(Rdata::Aaaa(a))
        }
        _ => None,
    }
}

pub fn encode_a(addr: [u8; 4]) -> (u16, u16, Vec<u8>) {
    (1, 4, addr.to_vec())
}

pub fn encode_aaaa(addr: [u8; 16]) -> (u16, u16, Vec<u8>) {
    (28, 16, addr.to_vec())
}

pub fn a_to_string(a: &[u8; 4]) -> String {
    format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_a_golden() {
        let (t, l, b) = encode_a([93, 184, 216, 34]);
        let r = parse_rdata(t, l, &b).unwrap();
        assert_eq!(r, Rdata::A([93, 184, 216, 34]));
        if let Rdata::A(a) = r {
            assert_eq!(a_to_string(&a), "93.184.216.34");
        }
    }

    #[test]
    fn parse_aaaa_golden() {
        let mut addr = [0u8; 16];
        addr[15] = 1;
        let (t, l, b) = encode_aaaa(addr);
        assert_eq!(parse_rdata(t, l, &b).unwrap(), Rdata::Aaaa(addr));
    }

    #[test]
    fn bad_rdlength_fails() {
        assert!(parse_rdata(1, 3, &[1, 2, 3]).is_none());
        assert!(parse_rdata(28, 4, &[0; 4]).is_none());
    }
}
