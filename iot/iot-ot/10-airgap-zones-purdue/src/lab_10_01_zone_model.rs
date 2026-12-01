//! Lab 10-01 — Purdue zone model
//!
//! **WHY:** Zones segment OT — Level 0–5 as data clarifies allowed conversations.
//! **WORKED EXAMPLE:** PLC=1, enterprise=5; compare levels.
//! **HARD MODE:** Wipe; add conduits; teach IEC 62443 zones/conduits.

pub fn level_of(asset: &str) -> f64 {
    match asset {
        "sensor" => 0.0,
        "plc" => 1.0,
        "hmi" => 2.0,
        "historian" => 3.0,
        "dmz_site" => 3.5,
        "corp_app" => 4.0,
        "cloud" => 5.0,
        _ => panic!("unknown asset"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels() {
        assert_eq!(level_of("plc"), 1.0);
        assert_eq!(level_of("cloud"), 5.0);
    }
}

