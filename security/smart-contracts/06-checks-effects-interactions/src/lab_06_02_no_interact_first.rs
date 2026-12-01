pub fn interact_first(steps:&[&str])->bool{ steps.first()==Some(&"interact") }
#[cfg(test)] mod tests { use super::*; #[test] fn n(){assert!(!interact_first(&["check","interact"]));} }
