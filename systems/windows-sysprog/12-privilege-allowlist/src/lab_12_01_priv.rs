pub fn priv_ok(p:&str, allow:&[&str])->bool{allow.contains(&p)}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(priv_ok("SeBackupPrivilege",&["SeBackupPrivilege"]));} }
