//! Lab 07-03 — Manual "derive" equivalent
//!
//! # Learn the hard way
//!
//! Derive macros expand to trait impls like these. Understand the expansion
//! before reaching for `syn`. If you cannot write it by hand, you cannot
//! debug the macro.

pub trait Named {
    fn name() -> &'static str;
}

pub struct User;
pub struct Order;

impl Named for User {
    fn name() -> &'static str {
        "User"
    }
}

impl Named for Order {
    fn name() -> &'static str {
        "Order"
    }
}

pub fn type_tag<T: Named>() -> &'static str {
    T::name()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(type_tag::<User>(), "User");
        assert_eq!(type_tag::<Order>(), "Order");
    }
}
