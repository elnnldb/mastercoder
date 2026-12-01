pub fn eth_addr_ok(a:&str)->bool{
  let r=a.strip_prefix("0x").unwrap_or(a);
  r.len()==40 && r.chars().all(|c| c.is_ascii_hexdigit())
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(eth_addr_ok("0x0123456789abcdef0123456789abcdef01234567"));} #[test] fn n(){assert!(!eth_addr_ok("0x123"));} }
