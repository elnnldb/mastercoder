//! Lab 13-01 — Contract delivery readiness gate
//!
//! **WHY:** Shipping requires auth, reentrancy, ERC-20 invariants, and proxy
//! controls all green. Partial readiness must not pass the gate.
//! **WORKED EXAMPLE:** all four true → Release; any false → Blocked with reasons.
//! **HARD MODE:** Wipe; rebuild DeliveryChecklist + evaluate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checklist {
    pub auth: bool,
    pub reentrancy: bool,
    pub erc20: bool,
    pub proxy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateDecision {
    Release,
    Blocked { missing: Vec<&'static str> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateErr {
    EmptyChecklist,
}

impl Checklist {
    pub fn all_green() -> Self {
        Self {
            auth: true,
            reentrancy: true,
            erc20: true,
            proxy: true,
        }
    }

    pub fn missing(&self) -> Vec<&'static str> {
        let mut m = Vec::new();
        if !self.auth {
            m.push("auth");
        }
        if !self.reentrancy {
            m.push("reentrancy");
        }
        if !self.erc20 {
            m.push("erc20");
        }
        if !self.proxy {
            m.push("proxy");
        }
        m
    }

    pub fn evaluate(&self) -> GateDecision {
        let missing = self.missing();
        if missing.is_empty() {
            GateDecision::Release
        } else {
            GateDecision::Blocked { missing }
        }
    }

    pub fn score(&self) -> u8 {
        [self.auth, self.reentrancy, self.erc20, self.proxy]
            .iter()
            .filter(|&&x| x)
            .count() as u8
    }
}

/// Compatibility struct + release bool.
pub struct G {
    pub auth: bool,
    pub reentrancy: bool,
    pub erc20: bool,
    pub proxy: bool,
}

pub fn release(g: G) -> bool {
    g.auth && g.reentrancy && g.erc20 && g.proxy
}

pub fn evaluate_g(g: G) -> Result<GateDecision, GateErr> {
    let c = Checklist {
        auth: g.auth,
        reentrancy: g.reentrancy,
        erc20: g.erc20,
        proxy: g.proxy,
    };
    Ok(c.evaluate())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_green_releases() {
        assert!(release(G {
            auth: true,
            reentrancy: true,
            erc20: true,
            proxy: true
        }));
        let d = Checklist::all_green().evaluate();
        assert_eq!(d, GateDecision::Release);
        assert_eq!(Checklist::all_green().score(), 4);
    }

    #[test]
    fn partial_blocks_with_reasons() {
        let c = Checklist {
            auth: true,
            reentrancy: false,
            erc20: true,
            proxy: false,
        };
        match c.evaluate() {
            GateDecision::Blocked { missing } => {
                assert!(missing.contains(&"reentrancy"));
                assert!(missing.contains(&"proxy"));
            }
            GateDecision::Release => panic!("expected block"),
        }
        assert!(!release(G {
            auth: true,
            reentrancy: true,
            erc20: false,
            proxy: true
        }));
    }
}
