pub struct CookieFlags { pub secure: bool, pub http_only: bool }
pub fn session_cookie_ok(f: &CookieFlags) -> bool { f.secure && f.http_only }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(session_cookie_ok(&CookieFlags{secure:true,http_only:true}));} #[test] fn n(){assert!(!session_cookie_ok(&CookieFlags{secure:false,http_only:true}));} }
