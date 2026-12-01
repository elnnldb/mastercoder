//! Lab 01-02 — Layout tag parse and NHWC↔NCHW index remap
//!
//! **WHY:** Mixing NCHW and NHWC without an explicit remap is a silent shape bug.
//! **WORKED EXAMPLE:** `"nchw"` / `"nhwc"` parse; unknown tags fail closed.
//! **HARD MODE:** Wipe; rebuild Layout + remap_index.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Nchw,
    Nhwc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutErr {
    Unknown,
    Empty,
    OutOfBounds,
}

pub fn parse_layout(s: &str) -> Result<Layout, LayoutErr> {
    match s.trim().to_ascii_lowercase().as_str() {
        "" => Err(LayoutErr::Empty),
        "nchw" => Ok(Layout::Nchw),
        "nhwc" => Ok(Layout::Nhwc),
        _ => Err(LayoutErr::Unknown),
    }
}

pub fn layout_ok(s: &str) -> bool {
    parse_layout(s).is_ok()
}

/// Map logical (n,c,h,w) into a flat offset for the given layout.
pub fn layout_index(
    layout: Layout,
    n: usize,
    c: usize,
    h: usize,
    w: usize,
    nn: usize,
    cc: usize,
    hh: usize,
    ww: usize,
) -> Result<usize, LayoutErr> {
    if n >= nn || c >= cc || h >= hh || w >= ww {
        return Err(LayoutErr::OutOfBounds);
    }
    let idx = match layout {
        Layout::Nchw => ((n * cc + c) * hh + h) * ww + w,
        Layout::Nhwc => ((n * hh + h) * ww + w) * cc + c,
    };
    Ok(idx)
}

/// Convert an NHWC flat index into the equivalent NCHW flat index for same logical coords.
pub fn nhwc_to_nchw_flat(
    flat_nhwc: usize,
    n: usize,
    c: usize,
    h: usize,
    w: usize,
) -> Result<usize, LayoutErr> {
    let plane = h.checked_mul(w).and_then(|v| v.checked_mul(c)).ok_or(LayoutErr::OutOfBounds)?;
    if plane == 0 {
        return Err(LayoutErr::OutOfBounds);
    }
    let ni = flat_nhwc / plane;
    if ni >= n {
        return Err(LayoutErr::OutOfBounds);
    }
    let rem = flat_nhwc % plane;
    let hw = h * w;
    let hi = rem / (w * c);
    let rem2 = rem % (w * c);
    let wi = rem2 / c;
    let ci = rem2 % c;
    layout_index(Layout::Nchw, ni, ci, hi, wi, n, c, h, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_known_layouts() {
        assert_eq!(parse_layout("NCHW"), Ok(Layout::Nchw));
        assert_eq!(parse_layout("nhwc"), Ok(Layout::Nhwc));
        assert!(layout_ok("nchw"));
        assert_eq!(parse_layout("nchw2"), Err(LayoutErr::Unknown));
        assert_eq!(parse_layout(""), Err(LayoutErr::Empty));
    }

    #[test]
    fn layout_index_differs() {
        // n=1,c=2,h=2,w=2 — channel-first vs channel-last diverge at (0,1,0,0)
        let nchw = layout_index(Layout::Nchw, 0, 1, 0, 0, 1, 2, 2, 2).unwrap();
        let nhwc = layout_index(Layout::Nhwc, 0, 1, 0, 0, 1, 2, 2, 2).unwrap();
        assert_eq!(nchw, 4);
        assert_eq!(nhwc, 1);
        assert_ne!(nchw, nhwc);
    }

    #[test]
    fn oob_and_remap() {
        assert_eq!(
            layout_index(Layout::Nchw, 0, 3, 0, 0, 1, 2, 2, 2),
            Err(LayoutErr::OutOfBounds)
        );
        // NHWC flat for (0,1,0,0) is 1; NCHW flat should be 4
        assert_eq!(nhwc_to_nchw_flat(1, 1, 2, 2, 2).unwrap(), 4);
    }
}
