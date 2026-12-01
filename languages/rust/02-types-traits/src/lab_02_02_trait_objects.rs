//! Lab 02-02 — dyn Trait vs impl Trait
//!
//! **WHY:** - `impl Trait` in args: static dispatch, monomorphized, no vtable. - `dyn Trait`: fat pointer, one copy of code, needs `Box`/`&` indirection. Use `dyn` for heterogeneous collections or stable ABI-ish plugin maps. Use `impl` when you have one concrete type at the call site.
//!
//! **WORKED EXAMPLE:** See lab 02-02: `greet_impl(Formal), "Hello"` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub trait Greeter {
    fn greet(&self) -> String;
}

pub struct Formal;
pub struct Casual;

impl Greeter for Formal {
    fn greet(&self) -> String {
        "Hello".into()
    }
}

impl Greeter for Casual {
    fn greet(&self) -> String {
        "hey".into()
    }
}

pub fn greet_impl(g: impl Greeter) -> String {
    g.greet()
}

pub fn make_greeter(kind: &str) -> Box<dyn Greeter> {
    match kind {
        "casual" => Box::new(Casual),
        _ => Box::new(Formal),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impl_and_dyn() {
        assert_eq!(greet_impl(Formal), "Hello");
        assert_eq!(greet_impl(Casual), "hey");
        assert_eq!(make_greeter("casual").greet(), "hey");
        assert_eq!(make_greeter("formal").greet(), "Hello");
    }
}
