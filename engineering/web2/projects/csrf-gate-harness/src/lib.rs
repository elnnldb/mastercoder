pub fn ok(session:&str, form:&str, method:&str)->bool{
  let needs = matches!(method, "POST"|"PUT"|"PATCH"|"DELETE");
  if !needs { return true; }
  !session.is_empty() && session==form
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(ok("t","t","POST"));} #[test] fn n(){assert!(!ok("t","x","POST"));} }
