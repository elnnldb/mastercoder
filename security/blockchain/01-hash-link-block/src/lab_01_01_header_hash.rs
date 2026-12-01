pub fn header_hash(prev:&str, body:&str)->String{ format!("h:{prev}:{body}") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(header_hash("p","b"), "h:p:b");} }
