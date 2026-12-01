//! Interface→zone map + trust matrix (default deny).

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone { Trust, Untrust, Dmz }

#[derive(Debug, Default)]
pub struct ZonePolicy {
    pub iface_zone: HashMap<String, Zone>,
    /// allowed src_zone → dst_zone edges
    pub allow: Vec<(Zone, Zone)>,
}

impl ZonePolicy {
    pub fn set_iface(&mut self, iface: &str, z: Zone) -> Result<(), &'static str> {
        if iface.trim().is_empty() { return Err("empty-iface"); }
        self.iface_zone.insert(iface.into(), z);
        Ok(())
    }

    pub fn allow_edge(&mut self, src: Zone, dst: Zone) {
        if !self.allow.contains(&(src, dst)) {
            self.allow.push((src, dst));
        }
    }

    pub fn evaluate(&self, in_iface: &str, out_iface: &str) -> Result<(), &'static str> {
        let src = self.iface_zone.get(in_iface).ok_or("unknown-in-iface")?;
        let dst = self.iface_zone.get(out_iface).ok_or("unknown-out-iface")?;
        if self.allow.iter().any(|(a, b)| a == src && b == dst) {
            Ok(())
        } else {
            Err("zone-deny")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pol() -> ZonePolicy {
        let mut p = ZonePolicy::default();
        p.set_iface("eth0", Zone::Trust).unwrap();
        p.set_iface("eth1", Zone::Untrust).unwrap();
        p.set_iface("eth2", Zone::Dmz).unwrap();
        p.allow_edge(Zone::Trust, Zone::Dmz);
        p.allow_edge(Zone::Dmz, Zone::Untrust);
        p
    }

    #[test]
    fn trust_to_dmz_ok() {
        assert!(pol().evaluate("eth0", "eth2").is_ok());
    }

    #[test]
    fn untrust_to_trust_denied() {
        assert_eq!(pol().evaluate("eth1", "eth0"), Err("zone-deny"));
    }

    #[test]
    fn unknown_iface_closed() {
        assert_eq!(pol().evaluate("eth9", "eth0"), Err("unknown-in-iface"));
    }
}
