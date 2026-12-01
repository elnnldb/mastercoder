pub struct Hdr<'a>{ pub prev:&'a str, pub work:u64 }
pub fn header_ok(h:&Hdr, expect_prev:&str)->bool{ h.prev==expect_prev && h.work>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(header_ok(&Hdr{prev:"p",work:1},"p"));} }
