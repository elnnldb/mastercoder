//! Lab 04-01 — catch_unwind host façade
//!
//! **WHY:** Isolating a buggy plugin must not tear down the whole worker
//! without a deliberate abort policy.
//! **WORKED EXAMPLE:** run_guarded converts panic payload to Err.
//! **HARD MODE:** Rebuild; panics become typed errors, not ignored.
//!
//! Failure modes: swallowed-panic · non-string-payload · double-panic-path

use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardErr {
    Panic(String),
    Task(String),
}

pub fn run_guarded<F>(f: F) -> Result<i32, GuardErr>
where
    F: FnOnce() -> Result<i32, String>,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(GuardErr::Task(e)),
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "non-string-panic".into()
            };
            Err(GuardErr::Panic(msg))
        }
    }
}

pub fn should_page(err: &GuardErr) -> bool {
    matches!(err, GuardErr::Panic(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_and_task_err() {
        assert_eq!(run_guarded(|| Ok(7)).unwrap(), 7);
        assert_eq!(
            run_guarded(|| Err("nope".into())),
            Err(GuardErr::Task("nope".into()))
        );
    }

    #[test]
    fn panic_captured() {
        let e = run_guarded(|| panic!("plugin exploded")).unwrap_err();
        assert_eq!(e, GuardErr::Panic("plugin exploded".into()));
        assert!(should_page(&e));
    }

    #[test]
    fn task_err_not_paged() {
        let e = GuardErr::Task("validation".into());
        assert!(!should_page(&e));
    }
}
