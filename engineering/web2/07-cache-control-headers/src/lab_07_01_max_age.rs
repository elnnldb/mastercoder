pub fn parse_max_age(cc:&str)->Option<u64>{
  for part in cc.split(',') {
    let p=part.trim();
    if let Some(v)=p.strip_prefix("max-age=") { return v.parse().ok(); }
  }
  None
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(parse_max_age("public, max-age=60"), Some(60));} }
