pub fn deny_run(key:&str)->bool{key.to_ascii_lowercase().contains("/run")}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(deny_run("HKCU/.../Run"));} }
