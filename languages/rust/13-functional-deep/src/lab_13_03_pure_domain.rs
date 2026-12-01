//! Lab 13-03 — Pure domain
//!
//! # Learn the hard way
//!
//! Pure core: no IO, no time, no RNG. Impure edges call in. Tests become
//! trivial. This is the FP win in Rust — not monad lectures.

#[derive(Debug, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, u32)>,
}

pub fn total_qty(cart: &Cart) -> u32 {
    cart.items.iter().map(|(_, q)| q).sum()
}

pub fn add_item(mut cart: Cart, name: impl Into<String>, qty: u32) -> Cart {
    cart.items.push((name.into(), qty));
    cart
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_cart() {
        let c = Cart { items: vec![] };
        let c = add_item(c, "a", 2);
        let c = add_item(c, "b", 3);
        assert_eq!(total_qty(&c), 5);
    }
}
