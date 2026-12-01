//! Lab 13-02 — Option/Result combinators
//!
//! # Learn the hard way
//!
//! `and_then` / `map` / `?` beat nested match pyramids. Short-circuit on
//! first Err — that is the point of Result pipelines.

pub fn parse_even(s: &str) -> Result<i32, &'static str> {
    let n: i32 = s.parse().map_err(|_| "parse")?;
    if n % 2 != 0 {
        return Err("odd");
    }
    Ok(n)
}

pub fn sum_evens(xs: &[&str]) -> Result<i32, &'static str> {
    xs.iter().try_fold(0, |acc, s| Ok(acc + parse_even(s)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinators() {
        assert_eq!(parse_even("4").unwrap(), 4);
        assert!(parse_even("3").is_err());
        assert_eq!(sum_evens(&["2", "4"]).unwrap(), 6);
        assert!(sum_evens(&["2", "x"]).is_err());
    }
}
