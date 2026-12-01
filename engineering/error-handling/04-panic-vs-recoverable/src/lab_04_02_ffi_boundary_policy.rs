//! Lab 04-02 — Panic must not cross FFI
//!
//! **WHY:** Unwinding across FFI is UB; production boundaries abort or convert.
//! **WORKED EXAMPLE:** BoundaryPolicy table for call directions.
//! **HARD MODE:** Unknown direction fails closed.
//!
//! Failure modes: unwind-across-ffi · missing-catch · unknown-direction

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryAction {
    ConvertToErrorCode,
    Abort,
    ForbiddenUnwind,
}

pub fn ffi_policy(direction: &str, may_panic: bool) -> Result<BoundaryAction, &'static str> {
    match (direction, may_panic) {
        ("rust-to-c", true) => Ok(BoundaryAction::ForbiddenUnwind),
        ("rust-to-c", false) => Ok(BoundaryAction::ConvertToErrorCode),
        ("c-to-rust", true) => Ok(BoundaryAction::ConvertToErrorCode),
        ("c-to-rust", false) => Ok(BoundaryAction::ConvertToErrorCode),
        ("rust-internal", true) => Ok(BoundaryAction::Abort),
        ("", _) => Err("empty-direction"),
        _ => Err("unknown-direction"),
    }
}

pub fn export_safe(action: BoundaryAction) -> bool {
    !matches!(action, BoundaryAction::ForbiddenUnwind)
}

pub fn checklist(directions: &[(&str, bool)]) -> Result<Vec<BoundaryAction>, &'static str> {
    if directions.is_empty() {
        return Err("empty-checklist");
    }
    let mut out = Vec::with_capacity(directions.len());
    for (d, p) in directions {
        let a = ffi_policy(d, *p)?;
        if !export_safe(a) {
            return Err("unwind-across-ffi");
        }
        out.push(a);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_to_c_panic_forbidden() {
        assert_eq!(
            ffi_policy("rust-to-c", true).unwrap(),
            BoundaryAction::ForbiddenUnwind
        );
        assert!(!export_safe(BoundaryAction::ForbiddenUnwind));
    }

    #[test]
    fn checklist_rejects_ffi_unwind() {
        assert_eq!(
            checklist(&[("rust-to-c", true)]),
            Err("unwind-across-ffi")
        );
        assert!(checklist(&[("c-to-rust", true), ("rust-to-c", false)]).is_ok());
    }

    #[test]
    fn unknown_closed() {
        assert_eq!(ffi_policy("java-to-rust", false), Err("unknown-direction"));
    }
}
