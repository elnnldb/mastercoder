pub struct Guard{ locked:bool }
impl Guard{ pub fn new()->Self{Self{locked:false}} pub fn enter(&mut self)->bool{ if self.locked{false}else{self.locked=true;true}} pub fn exit(&mut self){self.locked=false;} }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut g=Guard::new(); assert!(g.enter()); assert!(!g.enter()); g.exit(); assert!(g.enter()); } }
