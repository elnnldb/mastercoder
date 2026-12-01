//! Lab 15-02 — Partial failure batch
//!
//! # Learn the hard way
//!
//! One bad item must not invent a false all-OK or all-fail. Settle per item.

#[derive(Debug, PartialEq)]
pub struct BatchResult<T, E> {
    pub oks: Vec<T>,
    pub errs: Vec<E>,
}

pub fn settle_all<T, E, F>(items: Vec<T>, f: F) -> BatchResult<T, E>
where
    F: Fn(T) -> Result<T, E>,
{
    let mut oks = Vec::new();
    let mut errs = Vec::new();
    for item in items {
        match f(item) {
            Ok(v) => oks.push(v),
            Err(e) => errs.push(e),
        }
    }
    BatchResult { oks, errs }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial() {
        let r = settle_all(vec![1, 2, 3, 4], |x| if x % 2 == 0 { Ok(x) } else { Err(x) });
        assert_eq!(r.oks, vec![2, 4]);
        assert_eq!(r.errs, vec![1, 3]);
    }
}
