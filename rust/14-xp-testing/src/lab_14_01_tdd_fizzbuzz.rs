//! Lab 14-01 — TDD fizzbuzz
//!
//! # Learn the hard way
//!
//! Red → green → refactor. One assert at a time. The algorithm is trivial;
//! the discipline is the lesson.

pub fn fizzbuzz(n: u32) -> String {
    match (n % 3 == 0, n % 5 == 0) {
        (true, true) => "FizzBuzz".into(),
        (true, false) => "Fizz".into(),
        (false, true) => "Buzz".into(),
        (false, false) => n.to_string(),
    }
}

pub fn fizzbuzz_range(from: u32, to: u32) -> Vec<String> {
    (from..=to).map(fizzbuzz).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }

    #[test]
    fn range() {
        assert_eq!(fizzbuzz_range(14, 16), vec!["14", "FizzBuzz", "16"]);
    }
}
