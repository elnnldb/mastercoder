//! Lab 15-02 — Deny ship when any P0 cap missing
//!
//! **WHY:** Partial readiness is not readiness on authentication/encap paths.
//! **WORKED EXAMPLE:** Score P0 checklist: RADIUS, Diameter, SOCKS, RESP, VXLAN, Geneve.
//! **HARD MODE:** Wipe; rebuild `p0_checklist_ok`.

#[derive(Debug, Clone, Copy, Default)]
pub struct P0Caps {
    pub radius: bool,
    pub diameter: bool,
    pub socks5: bool,
    pub resp: bool,
    pub vxlan: bool,
    pub geneve: bool,
}

pub fn p0_checklist_ok(c: P0Caps) -> bool {
    c.radius && c.diameter && c.socks5 && c.resp && c.vxlan && c.geneve
}

pub fn missing_p0(c: P0Caps) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !c.radius {
        out.push("radius");
    }
    if !c.diameter {
        out.push("diameter");
    }
    if !c.socks5 {
        out.push("socks5");
    }
    if !c.resp {
        out.push("resp");
    }
    if !c.vxlan {
        out.push("vxlan");
    }
    if !c.geneve {
        out.push("geneve");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_ok() {
        let c = P0Caps {
            radius: true,
            diameter: true,
            socks5: true,
            resp: true,
            vxlan: true,
            geneve: true,
        };
        assert!(p0_checklist_ok(c));
        assert!(missing_p0(c).is_empty());
    }

    #[test]
    fn lists_missing() {
        let c = P0Caps {
            radius: true,
            diameter: false,
            socks5: true,
            resp: true,
            vxlan: true,
            geneve: true,
        };
        assert!(!p0_checklist_ok(c));
        assert_eq!(missing_p0(c), vec!["diameter"]);
    }
}
