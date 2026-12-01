//! Lab 06-03 — Boundary mapping
//!
//! # Learn the hard way
//!
//! Domain errors stay domain. At the HTTP/CLI edge, map to status + stable
//! codes. Never leak `Debug` of internals to clients.

#[derive(Debug, PartialEq)]
pub enum DomainError {
    NotFound,
    Unauthorized,
}

#[derive(Debug, PartialEq)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
}

pub fn to_api(err: DomainError) -> ApiError {
    match err {
        DomainError::NotFound => ApiError {
            status: 404,
            code: "NOT_FOUND",
        },
        DomainError::Unauthorized => ApiError {
            status: 401,
            code: "UNAUTHORIZED",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_errors() {
        assert_eq!(
            to_api(DomainError::NotFound),
            ApiError {
                status: 404,
                code: "NOT_FOUND"
            }
        );
        assert_eq!(
            to_api(DomainError::Unauthorized),
            ApiError {
                status: 401,
                code: "UNAUTHORIZED"
            }
        );
    }
}
