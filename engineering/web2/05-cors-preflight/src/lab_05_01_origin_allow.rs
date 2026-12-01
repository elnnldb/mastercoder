pub fn cors_allow(origin:&str, allow:&[&str])->bool{ allow.iter().any(|a| *a==origin) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(cors_allow("https://app.example", &["https://app.example"]));} #[test] fn n(){assert!(!cors_allow("https://evil", &["https://app.example"]));} }
