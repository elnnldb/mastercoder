pub fn allowed(key:&str, prefixes:&[&str])->bool{prefixes.iter().any(|p| key.starts_with(p))}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(allowed("HKLM/Software/App/x",&["HKLM/Software/App/"]));} }
