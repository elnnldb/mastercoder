//! Lab 09-01 — Upstream status remapping
//!
//! **WHY:** Gateways may normalize upstream 5xx / 429 into client-facing codes.
//! **WORKED EXAMPLE:** Remap table with passthrough default.
//! **HARD MODE:** Wipe; rebuild status map.

pub fn remap_status(upstream: u16, map: &[(u16, u16)]) -> u16 {
    for (from, to) in map {
        if *from == upstream {
            return *to;
        }
    }
    upstream
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaps_and_passthrough() {
        let map = [(502, 503), (429, 429)];
        assert_eq!(remap_status(502, &map), 503);
        assert_eq!(remap_status(200, &map), 200);
    }
}
