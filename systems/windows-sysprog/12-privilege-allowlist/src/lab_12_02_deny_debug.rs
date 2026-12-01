pub fn deny_debug(p:&str)->bool{p=="SeDebugPrivilege"}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(deny_debug("SeDebugPrivilege"));} }
