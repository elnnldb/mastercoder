//! Lab 01-02 — Parse step keyword
//!
//! **WHY:** Only Given/When/Then/And/But allowed.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn parse_step(line: &str) -> Result<(&str, &str), &'static str> {
    let t = line.trim();
    let (kw, rest) = t.split_once(' ').ok_or("no-space")?;
    match kw {
        "Given" | "When" | "Then" | "And" | "But" => {
            if rest.trim().is_empty() {
                return Err("empty-step");
            }
            Ok((kw, rest.trim()))
        }
        _ => Err("bad-keyword"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given() {
        let (k, b) = parse_step("Given a user").unwrap();
        assert_eq!(k, "Given");
        assert_eq!(b, "a user");
    }

    #[test]
    fn reject() {
        assert_eq!(parse_step("Maybe x"), Err("bad-keyword"));
        assert_eq!(parse_step("Given"), Err("no-space"));
    }
}
