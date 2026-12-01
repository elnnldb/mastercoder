pub struct Bucket { pub tokens: u32, pub cap: u32 }
impl Bucket { pub fn allow(&mut self) -> bool { if self.tokens==0 {false} else { self.tokens-=1; true } } pub fn refill(&mut self, n:u32){ self.tokens=(self.tokens+n).min(self.cap);} }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut b=Bucket{tokens:1,cap:1}; assert!(b.allow()); assert!(!b.allow()); } }
