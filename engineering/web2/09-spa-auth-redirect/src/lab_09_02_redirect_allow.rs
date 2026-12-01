pub fn redirect_ok(url:&str, allow_prefixes:&[&str])->bool{ allow_prefixes.iter().any(|p| url.starts_with(p)) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(redirect_ok("https://app/cb", &["https://app/"]));} #[test] fn n(){assert!(!redirect_ok("https://evil/", &["https://app/"]));} }
