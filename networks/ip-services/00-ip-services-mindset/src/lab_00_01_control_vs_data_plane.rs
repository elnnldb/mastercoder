//! Lab 00-01 — Control-plane vs data-plane services
//!
//! **WHY:** DNS/DHCP/NTP/BGP/SNMP are control/management plane; forwarding is data plane.
//! **WORKED EXAMPLE:** Classify services by plane.
//! **HARD MODE:** Wipe; rebuild classification.
//! DEFENSIVE — structure only; no live probing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    Control,
    Data,
    Management,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Dns,
    Dhcp,
    Ntp,
    Bgp,
    Snmp,
    PacketForward,
    IcmpEcho,
    Lldp,
    Ospf,
}

pub fn plane_of(s: Service) -> Plane {
    match s {
        Service::PacketForward => Plane::Data,
        Service::IcmpEcho => Plane::Data,
        Service::Snmp | Service::Lldp => Plane::Management,
        Service::Dns | Service::Dhcp | Service::Ntp | Service::Bgp | Service::Ospf => Plane::Control,
    }
}

pub fn is_control_plane(s: Service) -> bool {
    plane_of(s) == Plane::Control
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_bgp_are_control() {
        assert!(is_control_plane(Service::Dns));
        assert!(is_control_plane(Service::Bgp));
        assert_eq!(plane_of(Service::Dhcp), Plane::Control);
    }

    #[test]
    fn forward_is_data() {
        assert_eq!(plane_of(Service::PacketForward), Plane::Data);
    }

    #[test]
    fn snmp_is_management() {
        assert_eq!(plane_of(Service::Snmp), Plane::Management);
        assert_eq!(plane_of(Service::Lldp), Plane::Management);
    }
}
