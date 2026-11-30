//! Lab 12-03 — Middleware chain
//!
//! # Learn the hard way
//!
//! Last `wrap` is outermost. call(3): outer does `next(3)*2`, next adds 1
//! → (3+1)*2 = 8. Get the onion order wrong and auth/logging silently break.
//!
//! Implementation note: the previous handler must be `Arc`-shared so each
//! call can build a `next` thunk without moving the boxed `Fn` twice.

use std::sync::Arc;

pub type Handler = Box<dyn Fn(i32) -> i32 + Send + Sync>;

pub struct Chain {
    handler: Handler,
}

impl Chain {
    pub fn new(handler: Handler) -> Self {
        Chain { handler }
    }

    pub fn wrap<F>(self, mw: F) -> Self
    where
        F: Fn(i32, Handler) -> i32 + Send + Sync + 'static,
    {
        let next = Arc::new(self.handler);
        Chain {
            handler: Box::new(move |req| {
                let next = Arc::clone(&next);
                let as_handler: Handler = Box::new(move |r| (next)(r));
                mw(req, as_handler)
            }),
        }
    }

    pub fn call(&self, req: i32) -> i32 {
        (self.handler)(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middleware_order() {
        let c = Chain::new(Box::new(|x| x))
            .wrap(|x, next| next(x) + 1)
            .wrap(|x, next| next(x) * 2);
        assert_eq!(c.call(3), 8);
    }
}
