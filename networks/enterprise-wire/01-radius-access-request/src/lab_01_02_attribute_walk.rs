//! Lab 01-02 — RADIUS attribute TLV walk with cap
//!
//! **WHY:** Malformed TLV lengths enable out-of-bounds reads in naive parsers.
//! **WORKED EXAMPLE:** Stop at first illegal attribute length.
//! **HARD MODE:** Wipe; rebuild `walk_radius_attributes`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadiusAttr<'a> {
    pub typ: u8,
    pub value: &'a [u8],
}

pub fn walk_radius_attributes<'a>(
    body: &'a [u8],
    max_attrs: usize,
) -> Result<Vec<RadiusAttr<'a>>, &'static str> {
    if body.len() < 16 {
        return Err("missing-authenticator");
    }
    let mut attrs = Vec::new();
    let mut off = 16usize;
    while off < body.len() {
        if attrs.len() >= max_attrs {
            return Err("too-many-attrs");
        }
        if off + 2 > body.len() {
            return Err("truncated-attr-header");
        }
        let typ = body[off];
        let len = body[off + 1] as usize;
        if len < 2 {
            return Err("attr-len-too-small");
        }
        if off + len > body.len() {
            return Err("attr-past-end");
        }
        let value = &body[off + 2..off + len];
        attrs.push(RadiusAttr { typ, value });
        off += len;
    }
    Ok(attrs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_ok() {
        let mut body = vec![0u8; 16];
        body.extend([1u8, 6, 0, 1, 2, 3]); // type 1, len 6
        let v = walk_radius_attributes(&body, 8).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].value, &[0, 1, 2, 3]);
    }

    #[test]
    fn rejects_bad_len() {
        let mut body = vec![0u8; 16];
        body.extend([1u8, 1]); // len 1 invalid
        assert_eq!(walk_radius_attributes(&body, 8), Err("attr-len-too-small"));
    }
}
