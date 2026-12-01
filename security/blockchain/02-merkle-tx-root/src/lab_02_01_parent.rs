pub fn parent(a:&str,b:&str)->String{ format!("{a}|{b}") }
pub fn root2(a:&str,b:&str,c:&str,d:&str)->String{ parent(&parent(a,b), &parent(c,d)) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(root2("a","b","c","d"), "a|b|c|d");} }
