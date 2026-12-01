//! Lab 14-02 — Story estimate
//!
//! **WHY:** Planning poker aggregates. Use median to resist anchors/outliers.
//! **WORKED EXAMPLE:** votes [1,2,2,8] → median 2; flag disagreement if span wide.
//! **HARD MODE:** blank and rebuild.

pub fn estimate(votes: &[i32]) -> Result<i32, &'static str> {
    if votes.is_empty() {
        return Err("empty");
    }
    let mut xs = votes.to_vec();
    xs.sort();
    let mid = xs.len() / 2;
    if xs.len() % 2 == 1 {
        Ok(xs[mid])
    } else {
        // Python statistics.median for even ints returns average; int() truncates toward 0
        // For [1,2,2,8] median is 2.0 → 2. For even count of ints, Python 3 statistics.median
        // returns float average of two middle. int(2.0)=2.
        let avg = (xs[mid - 1] as f64 + xs[mid] as f64) / 2.0;
        Ok(avg as i32)
    }
}

pub fn high_disagreement(votes: &[i32], max_span: i32) -> bool {
    if votes.len() < 2 {
        return false;
    }
    let mut xs = votes.to_vec();
    xs.sort();
    xs[xs.len() - 1] - xs[0] > max_span
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median() {
        assert_eq!(estimate(&[1, 2, 2, 8]).unwrap(), 2);
        assert!(high_disagreement(&[1, 2, 2, 8], 3));
        assert!(!high_disagreement(&[2, 2, 3, 3], 3));
    }
}
