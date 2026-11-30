//! Lab 07-01 — macro_rules! hashmap!
//!
//! # Learn the hard way
//!
//! Macros match token trees. Prefer a function helper for the real work;
//! the macro is only syntax sugar. `#[macro_export]` items live at the
//! crate root — use `$crate::` paths.

use std::collections::HashMap;
use std::hash::Hash;

pub fn hashmap_impl<K, V, I>(iter: I) -> HashMap<K, V>
where
    K: Eq + Hash,
    I: IntoIterator<Item = (K, V)>,
{
    iter.into_iter().collect()
}

#[macro_export]
macro_rules! hashmap {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        $crate::lab_07_01_decl_macro::hashmap_impl([ $( ($k, $v) ),* ])
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn build_via_helper() {
        let m: HashMap<_, _> = hashmap_impl([("a", 1), ("b", 2)]);
        assert_eq!(m.get("a"), Some(&1));
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn build_via_macro() {
        let m: HashMap<&str, i32> = crate::hashmap!["a" => 1, "b" => 2,];
        assert_eq!(m.get("a"), Some(&1));
        assert_eq!(m.get("b"), Some(&2));
        assert_eq!(m.len(), 2);
    }
}
