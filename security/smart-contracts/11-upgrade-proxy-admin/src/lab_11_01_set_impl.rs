pub fn set_impl(admin:&str, caller:&str, impl_addr:&str)->bool{
  caller==admin && !impl_addr.is_empty() && impl_addr!="0x0"
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(set_impl("a","a","0x1"));} #[test] fn n(){assert!(!set_impl("a","b","0x1"));} }
