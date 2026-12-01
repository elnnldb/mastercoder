//! Lab 13-01 — Depth cap fail-closed
//!
//! **WHY:** Nested structures need hard depth caps (parser bombs).
//! **WORKED EXAMPLE:** Nested paren depth with MAX; never accept deeper.
//! **HARD MODE:** Wipe; rebuild check_depth.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepthErr {
    Exceeded { depth: usize, max: usize },
    Unbalanced,
}

pub fn check_depth(input: &str, max: usize) -> Result<usize, DepthErr> {
    let mut depth = 0usize;
    let mut peak = 0usize;
    for ch in input.chars() {
        match ch {
            '(' => {
                depth += 1;
                if depth > max {
                    return Err(DepthErr::Exceeded { depth, max });
                }
                peak = peak.max(depth);
            }
            ')' => {
                if depth == 0 {
                    return Err(DepthErr::Unbalanced);
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(DepthErr::Unbalanced);
    }
    Ok(peak)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_within_cap() {
        assert_eq!(check_depth("(())", 2).unwrap(), 2);
    }

    #[test]
    fn fails_closed() {
        assert_eq!(
            check_depth("((()))", 2),
            Err(DepthErr::Exceeded { depth: 3, max: 2 })
        );
    }
}
