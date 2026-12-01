//! Lab 09-01 — GPI chip-select timing window
//! Failure modes: cs-inactive · timing-violation · bad-order

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Rising,
    Falling,
}

#[derive(Debug, Clone, Copy)]
pub struct CsWindow {
    pub assert_tick: u64,
    pub first_edge_tick: u64,
    pub min_setup_ticks: u64,
}

pub fn check_cs_setup(w: CsWindow) -> Result<(), &'static str> {
    if w.first_edge_tick < w.assert_tick {
        return Err("bad-order");
    }
    let setup = w.first_edge_tick - w.assert_tick;
    if setup < w.min_setup_ticks {
        Err("timing-violation")
    } else {
        Ok(())
    }
}

pub fn require_cs_active(active: bool) -> Result<(), &'static str> {
    if active {
        Ok(())
    } else {
        Err("cs-inactive")
    }
}

pub fn bitbang_step(cs_active: bool, edge: Edge, ticks_since_cs: u64, min_setup: u64) -> Result<Edge, &'static str> {
    require_cs_active(cs_active)?;
    if ticks_since_cs < min_setup {
        return Err("timing-violation");
    }
    Ok(edge)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cs_setup() {
        assert!(check_cs_setup(CsWindow {
            assert_tick: 10,
            first_edge_tick: 20,
            min_setup_ticks: 5,
        })
        .is_ok());
        assert_eq!(
            check_cs_setup(CsWindow {
                assert_tick: 10,
                first_edge_tick: 12,
                min_setup_ticks: 5,
            }),
            Err("timing-violation")
        );
        assert_eq!(
            check_cs_setup(CsWindow {
                assert_tick: 10,
                first_edge_tick: 5,
                min_setup_ticks: 1,
            }),
            Err("bad-order")
        );
    }

    #[test]
    fn step() {
        assert_eq!(bitbang_step(false, Edge::Rising, 10, 1), Err("cs-inactive"));
        assert_eq!(bitbang_step(true, Edge::Falling, 0, 1), Err("timing-violation"));
        assert_eq!(bitbang_step(true, Edge::Rising, 2, 1).unwrap(), Edge::Rising);
    }
}
