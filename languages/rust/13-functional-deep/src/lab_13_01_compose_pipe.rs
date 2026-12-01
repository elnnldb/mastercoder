//! Lab 13-01 — compose / pipe
//!
//! # Learn the hard way
//!
//! `compose(f,g)(x) = f(g(x))`. `pipe(g,f)(x) = f(g(x))` — same math,
//! different reading order. Prefer pipe for left-to-right data flow.

pub fn compose<A, B, C>(f: impl Fn(B) -> C, g: impl Fn(A) -> B) -> impl Fn(A) -> C {
    move |x| f(g(x))
}

pub fn pipe<A, B, C>(g: impl Fn(A) -> B, f: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| f(g(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose_pipe() {
        let add1 = |x: i32| x + 1;
        let times2 = |x: i32| x * 2;
        assert_eq!(compose(times2, add1)(3), 8);
        assert_eq!(pipe(add1, times2)(3), 8);
    }
}
