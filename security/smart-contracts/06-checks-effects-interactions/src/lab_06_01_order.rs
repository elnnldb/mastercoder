pub fn cei_ok(steps:&[&str])->bool{ steps==["check","effect","interact"] }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(cei_ok(&["check","effect","interact"]));} #[test] fn n(){assert!(!cei_ok(&["interact","effect","check"]));} }
