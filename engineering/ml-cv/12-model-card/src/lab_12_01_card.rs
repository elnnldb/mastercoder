pub struct Card<'a> { pub name:&'a str, pub metrics:&'a str, pub data_summary:&'a str }
pub fn complete(c:&Card) -> bool { !c.name.is_empty()&&!c.metrics.is_empty()&&!c.data_summary.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(complete(&Card{name:"m",metrics:"f1",data_summary:"n=10"}));} }
