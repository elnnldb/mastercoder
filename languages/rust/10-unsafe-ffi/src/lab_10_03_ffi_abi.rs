//! Lab 10-03 — FFI ABI sketch
//!
//! # Learn the hard way
//!
//! `#[repr(C)]` + `extern "C"` fix layout and calling convention.
//! Never pass Rust `&str` across a C boundary — pointer + length.

#[repr(C)]
pub struct PointC {
    pub x: i32,
    pub y: i32,
}

pub extern "C" fn point_add(a: PointC, b: PointC) -> PointC {
    PointC {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

pub fn round_trip(p: PointC) -> PointC {
    point_add(p, PointC { x: 0, y: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let r = point_add(PointC { x: 1, y: 2 }, PointC { x: 3, y: 4 });
        assert_eq!((r.x, r.y), (4, 6));
    }
}
