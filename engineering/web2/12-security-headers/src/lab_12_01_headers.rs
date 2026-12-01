pub fn required(present: &[&str]) -> bool {
  ["content-security-policy","x-frame-options","strict-transport-security"].iter().all(|h| present.iter().any(|p| p.eq_ignore_ascii_case(h)))
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(required(&["Content-Security-Policy","X-Frame-Options","Strict-Transport-Security"]));} }
