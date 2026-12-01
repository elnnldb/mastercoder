pub fn has_role(roles:&[&str], need:&str)->bool{ roles.iter().any(|r| *r==need) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(has_role(&["admin"],"admin"));} }
