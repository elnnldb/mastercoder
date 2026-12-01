pub fn layout_ok(s:&str) -> bool { s=="nchw" || s=="nhwc" }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(layout_ok("nchw"));} }
