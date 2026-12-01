//! Lab 06-02 — Geneve option TLV walk with cap
//!
//! **WHY:** Option classes can carry opaque policy; cap count and length.
//! **WORKED EXAMPLE:** Parse class/type/len triplets after fixed header.
//! **HARD MODE:** Wipe; rebuild `walk_geneve_options`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneveOpt {
    pub class: u16,
    pub opt_type: u8,
    pub length: u8,
}

pub fn walk_geneve_options(buf: &[u8], max_opts: usize) -> Result<Vec<GeneveOpt>, &'static str> {
    if buf.len() < 8 {
        return Err("short");
    }
    let words = (buf[0] & 0x3F) as usize;
    let mut off = 8usize;
    let end = off + words * 4;
    if buf.len() < end {
        return Err("short-option-block");
    }
    let mut out = Vec::new();
    while off + 4 <= end {
        if out.len() >= max_opts {
            return Err("too-many-opts");
        }
        let class = u16::from_be_bytes([buf[off], buf[off + 1]]);
        let opt_type = buf[off + 2];
        let length = buf[off + 3];
        if length < 4 {
            return Err("opt-len-too-small");
        }
        out.push(GeneveOpt {
            class,
            opt_type,
            length,
        });
        off += length as usize;
        let pad = (4 - (length % 4)) % 4;
        off += pad as usize;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_opts() {
        let buf = [0, 0, 0, 0, 0, 0, 1, 0];
        assert!(walk_geneve_options(&buf, 4).unwrap().is_empty());
    }
}
