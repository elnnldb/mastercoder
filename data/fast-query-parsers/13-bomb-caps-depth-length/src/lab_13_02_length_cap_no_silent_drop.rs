//! Lab 13-02 — Length cap no silent drop
//!
//! **WHY:** Accepted input must not be silently truncated at caps.
//! **WORKED EXAMPLE:** parse_capped rejects over-max; never returns prefix.
//! **HARD MODE:** Wipe; rebuild parse_capped.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapErr {
    TooLong { len: usize, max: usize },
}

pub fn parse_capped(input: &str, max: usize) -> Result<&str, CapErr> {
    if input.len() > max {
        return Err(CapErr::TooLong {
            len: input.len(),
            max,
        });
    }
    Ok(input)
}

/// Anti-pattern retained for teaching contrast.
pub fn parse_lossy_prefix(input: &str, max: usize) -> &str {
    &input[..input.len().min(max)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_not_truncate() {
        let s = "abcdefgh";
        assert_eq!(
            parse_capped(s, 4),
            Err(CapErr::TooLong { len: 8, max: 4 })
        );
        // contrast: lossy would return "abcd" — forbidden for accepted path
        assert_eq!(parse_lossy_prefix(s, 4), "abcd");
    }

    #[test]
    fn accept_full() {
        assert_eq!(parse_capped("abcd", 4).unwrap(), "abcd");
    }
}
