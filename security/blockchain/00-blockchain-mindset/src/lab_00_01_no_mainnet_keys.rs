pub fn mode_ok(m:&str)->bool{ m=="host-facade" || m=="testnet-sim" }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(mode_ok("host-facade"));} #[test] fn n(){assert!(!mode_ok("mainnet-keys"));} }
