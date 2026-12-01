pub fn origin(scheme:&str, host:&str, port:u16) -> String { format!("{scheme}://{host}:{port}") }
pub fn same(a:&str,b:&str)->bool{a==b}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(same(&origin("https","a.com",443), &origin("https","a.com",443)));} #[test] fn n(){assert!(!same(&origin("https","a.com",443), &origin("https","b.com",443)));} }
