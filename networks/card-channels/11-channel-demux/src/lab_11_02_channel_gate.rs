//! Lab 11-02 — Channel range / demux routing gate
//! Failure modes: channel-oor · unknown-route · empty-route-table

use crate::lab_11_01_cla_channel::demux_basic_cla;
use std::collections::HashMap;

pub const MAX_CHANNEL: u8 = 19;

pub fn require_in_range(channel: u8) -> Result<u8, &'static str> {
    if channel > MAX_CHANNEL {
        Err("channel-oor")
    } else {
        Ok(channel)
    }
}

pub fn demux_route<'a>(
    table: &'a HashMap<u8, &'a str>,
    cla: u8,
) -> Result<&'a str, &'static str> {
    if table.is_empty() {
        return Err("empty-route-table");
    }
    let view = demux_basic_cla(cla)?;
    require_in_range(view.channel)?;
    table.get(&view.channel).copied().ok_or("unknown-route")
}

pub fn open_channel(used: &[u8], want: u8) -> Result<u8, &'static str> {
    require_in_range(want)?;
    if used.contains(&want) {
        Err("channel-busy")
    } else {
        Ok(want)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_and_route() {
        assert_eq!(require_in_range(20), Err("channel-oor"));
        assert_eq!(require_in_range(19).unwrap(), 19);
        let mut t = HashMap::new();
        t.insert(0, "isd");
        t.insert(1, "app");
        assert_eq!(demux_route(&t, 0x01).unwrap(), "app");
        assert_eq!(demux_route(&t, 0x02), Err("unknown-route"));
        assert_eq!(demux_route(&HashMap::new(), 0x00), Err("empty-route-table"));
    }

    #[test]
    fn open() {
        assert_eq!(open_channel(&[0, 1], 1), Err("channel-busy"));
        assert_eq!(open_channel(&[0, 1], 2).unwrap(), 2);
        assert_eq!(open_channel(&[], 25), Err("channel-oor"));
    }
}
