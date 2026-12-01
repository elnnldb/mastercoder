//! Lab 10-01 — repr(C) layout
//!
//! **WHY:** FFI-safe types need predictable layout. `repr(C)` is the mental model
//! for what cbindgen / C consumers will see.
//! **WORKED EXAMPLE:** size/align checks on a C-compatible struct sketch.
//! **HARD MODE:** rebuild; explain why String is not FFI-safe.

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CPoint {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CHeader {
    pub version: u32,
    pub flags: u32,
    pub point: CPoint,
}

pub fn header_size() -> usize {
    std::mem::size_of::<CHeader>()
}

pub fn is_ffi_safe_primitive(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" | "f32" | "f64" | "bool" | "*const c_void" | "*mut c_char"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_non_zero() {
        assert_eq!(std::mem::size_of::<CPoint>(), 8);
        assert!(header_size() >= 16);
        assert_eq!(std::mem::align_of::<CHeader>(), 4);
    }

    #[test]
    fn rejects_rust_string() {
        assert!(!is_ffi_safe_primitive("String"));
        assert!(is_ffi_safe_primitive("u32"));
    }
}
