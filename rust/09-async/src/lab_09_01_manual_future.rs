//! Lab 09-01 — Manual Future
//!
//! # Learn the hard way
//!
//! `async` desugars to a state machine implementing `Future`.
//! `poll` returns `Pending` (register waker) or `Ready`. Write one by hand
//! once so the magic dies.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Immediate<T>(pub Option<T>);

impl<T> Future for Immediate<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        // No self-referential fields — projecting with get_unchecked_mut is sound here.
        // (Teaching point: real async state machines often need pin projection carefully.)
        let this = unsafe { self.get_unchecked_mut() };
        Poll::Ready(this.0.take().expect("Immediate polled after Ready"))
    }
}

pub fn immediate<T>(value: T) -> Immediate<T> {
    Immediate(Some(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::task::{RawWaker, RawWakerVTable, Waker};

    fn dummy_waker() -> Waker {
        fn clone(_: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }
        fn wake(_: *const ()) {}
        fn wake_by_ref(_: *const ()) {}
        fn drop(_: *const ()) {}
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);
        unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
    }

    #[test]
    fn polls_ready() {
        let mut f = immediate(42);
        let w = dummy_waker();
        let mut cx = Context::from_waker(&w);
        match Pin::new(&mut f).poll(&mut cx) {
            Poll::Ready(v) => assert_eq!(v, 42),
            Poll::Pending => panic!("expected Ready"),
        }
    }
}
