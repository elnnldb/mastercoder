//! Lab 01-01 — Future + callback completion
//!
//! **WHY:** Callbacks and futures are the language of async messaging boundaries.
//! **WORKED EXAMPLE:** set_result notifies waiters and callbacks once.
//! **HARD MODE:** Wipe; ensure double-complete is rejected; teach race on late callback.

pub struct Future<T> {
    done: bool,
    result: Option<T>,
    error: Option<String>,
    callbacks: Vec<Box<dyn FnMut(&FutureView<T>)>>,
}

pub struct FutureView<T> {
    done: bool,
    result: Option<T>,
    error: Option<String>,
}

impl<T: Clone> FutureView<T> {
    pub fn result(&self) -> Result<T, String> {
        assert!(self.done, "not done");
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        Ok(self.result.clone().expect("result"))
    }
    pub fn done(&self) -> bool { self.done }
}

impl<T: Clone> Future<T> {
    pub fn new() -> Self {
        Self { done: false, result: None, error: None, callbacks: Vec::new() }
    }
    pub fn add_done_callback<F: FnMut(&FutureView<T>) + 'static>(&mut self, mut cb: F) {
        if self.done {
            let view = self.view();
            cb(&view);
        } else {
            self.callbacks.push(Box::new(cb));
        }
    }
    fn view(&self) -> FutureView<T> {
        FutureView { done: self.done, result: self.result.clone(), error: self.error.clone() }
    }
    pub fn set_result(&mut self, value: T) {
        self.complete(Some(value), None);
    }
    pub fn set_exception(&mut self, exc: String) {
        self.complete(None, Some(exc));
    }
    fn complete(&mut self, value: Option<T>, exc: Option<String>) {
        assert!(!self.done, "future already completed");
        self.done = true;
        self.result = value;
        self.error = exc;
        let view = self.view();
        let mut cbs = std::mem::take(&mut self.callbacks);
        for cb in cbs.iter_mut() {
            cb(&view);
        }
    }
    pub fn result(&self) -> Result<T, String> { self.view().result() }
    pub fn done(&self) -> bool { self.done }
}

impl<T: Clone> Default for Future<T> {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn callback_and_result() {
        let mut f = Future::new();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s2 = seen.clone();
        f.add_done_callback(move |fut| s2.borrow_mut().push(fut.result().unwrap()));
        f.set_result("ok".to_string());
        assert_eq!(*seen.borrow(), vec!["ok".to_string()]);
        assert_eq!(f.result().unwrap(), "ok");
    }
    #[test]
    fn late_callback_and_double_complete() {
        let mut f = Future::new();
        f.set_result(1_i32);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s2 = seen.clone();
        f.add_done_callback(move |fut| s2.borrow_mut().push(fut.result().unwrap()));
        assert_eq!(*seen.borrow(), vec![1]);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f.set_result(2)));
        assert!(r.is_err());
    }
}
