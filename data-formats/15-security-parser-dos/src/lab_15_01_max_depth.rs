//! Lab 15-01 — Max nesting depth
//!
//! **WHY:** Deep nesting is a classic parser DoS vector — bound it.
//! **WORKED EXAMPLE:** depth>max → error. Defensive only.
//! **HARD MODE:** Rebuild depth-limited JSON array walker.

#[derive(Debug, PartialEq, Eq)]
pub enum DepthError { TooDeep, BadInput }

pub fn max_array_depth(input: &str, max: usize) -> Result<usize, DepthError> {
    let mut depth = 0usize;
    let mut peak = 0usize;
    for c in input.chars() {
        match c {
            '[' => {
                depth += 1;
                if depth > max { return Err(DepthError::TooDeep); }
                peak = peak.max(depth);
            }
            ']' => { depth = depth.saturating_sub(1); }
            _ => {}
        }
    }
    if depth != 0 { return Err(DepthError::BadInput); }
    Ok(peak)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_depth() {
        assert_eq!(max_array_depth("[[[1]]]", 3).unwrap(), 3);
        assert_eq!(max_array_depth("[[[[1]]]]", 3), Err(DepthError::TooDeep));
    }
}
