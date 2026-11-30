//! Lab 06-01 — Typed errors
//!
//! # Learn the hard way
//!
//! Stringly errors (`Box<dyn Error>` everywhere) lose matchability.
//! Enums + `Display` + `Error` let boundaries map to status codes.
//! "Not found" is a `Result`, not a panic.

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound { resource: String, id: String },
    Validation(String),
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound { resource, id } => {
                write!(f, "{resource} {id} not found")
            }
            AppError::Validation(m) => write!(f, "validation: {m}"),
            AppError::Internal(m) => write!(f, "internal: {m}"),
        }
    }
}

impl std::error::Error for AppError {}

pub fn find_scan(id: &str) -> Result<u64, AppError> {
    if id.is_empty() {
        return Err(AppError::Validation("empty id".into()));
    }
    if id == "0" {
        return Err(AppError::NotFound {
            resource: "Scan".into(),
            id: id.into(),
        });
    }
    id.parse::<u64>()
        .map_err(|_| AppError::Validation(format!("bad id: {id}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_found_shape() {
        let e = find_scan("0").unwrap_err();
        assert!(matches!(e, AppError::NotFound { .. }));
        assert!(e.to_string().to_lowercase().contains("scan"));
    }

    #[test]
    fn validation() {
        assert!(matches!(find_scan("").unwrap_err(), AppError::Validation(_)));
    }

    #[test]
    fn ok_parse() {
        assert_eq!(find_scan("2690").unwrap(), 2690);
    }
}
