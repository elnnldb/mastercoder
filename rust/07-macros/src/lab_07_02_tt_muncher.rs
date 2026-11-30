//! Lab 07-02 — TT muncher (`count_exprs!`)
//!
//! # Learn the hard way
//!
//! TT munchers recurse, peeling one token at a time. Easy to get wrong
//! recursion paths with `$crate`. Test the macro itself — not only a runtime twin.

pub fn count_items<T>(xs: &[T]) -> usize {
    xs.len()
}

#[macro_export]
macro_rules! count_exprs {
    () => { 0 };
    ($x:expr) => { 1 };
    ($x:expr, $($rest:expr),+ $(,)?) => {
        1 + $crate::count_exprs!($($rest),+)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_runtime() {
        assert_eq!(count_items(&[1, 2, 3]), 3);
    }

    #[test]
    fn count_macro() {
        assert_eq!(crate::count_exprs!(), 0);
        assert_eq!(crate::count_exprs!(a), 1);
        assert_eq!(crate::count_exprs!(a, b, c), 3);
        assert_eq!(crate::count_exprs!(1, 2, 3, 4,), 4);
    }
}
