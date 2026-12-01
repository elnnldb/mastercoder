//! Lab 15-01 — Enterprise wire delivery gate
//!
//! **WHY:** Shipping parsers without caps/allowlists recreates wire-edge outages.
//! **WORKED EXAMPLE:** Conjunction of readiness flags across P0/P1 protocols.
//! **HARD MODE:** Wipe; rebuild `enterprise_gate`.

#[derive(Debug, Clone, Copy, Default)]
pub struct WireShipFlags {
    pub length_caps: bool,
    pub allowlists: bool,
    pub fail_closed: bool,
    pub no_live_socket: bool,
    pub harness_green: bool,
}

pub fn enterprise_gate(f: WireShipFlags) -> bool {
    f.length_caps && f.allowlists && f.fail_closed && f.no_live_socket && f.harness_green
}

pub fn ready_count(f: WireShipFlags) -> u8 {
    [
        f.length_caps,
        f.allowlists,
        f.fail_closed,
        f.no_live_socket,
        f.harness_green,
    ]
    .into_iter()
    .filter(|b| *b)
    .count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_green() {
        let f = WireShipFlags {
            length_caps: true,
            allowlists: true,
            fail_closed: true,
            no_live_socket: true,
            harness_green: true,
        };
        assert!(enterprise_gate(f));
        assert_eq!(ready_count(f), 5);
    }
}
