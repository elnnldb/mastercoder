//! Lab 07-01 — Parse gRPC status
//!
//! **WHY:** Treating UNAVAILABLE like INVALID_ARGUMENT causes retry storms or silent loss.
//! **HARD MODE:** Wipe; rebuild parse/classify.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcStatus {
    Ok,
    Cancelled,
    InvalidArgument,
    DeadlineExceeded,
    NotFound,
    Unavailable,
    Internal,
    Unknown,
}

pub fn parse_status(code: i32) -> GrpcStatus {
    match code {
        0 => GrpcStatus::Ok,
        1 => GrpcStatus::Cancelled,
        3 => GrpcStatus::InvalidArgument,
        4 => GrpcStatus::DeadlineExceeded,
        5 => GrpcStatus::NotFound,
        13 => GrpcStatus::Internal,
        14 => GrpcStatus::Unavailable,
        _ => GrpcStatus::Unknown,
    }
}

pub fn retriable(s: GrpcStatus) -> bool {
    matches!(s, GrpcStatus::DeadlineExceeded | GrpcStatus::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_and_unavailable() {
        assert_eq!(parse_status(0), GrpcStatus::Ok);
        assert!(retriable(parse_status(14)));
        assert!(!retriable(parse_status(3)));
    }

    #[test]
    fn unknown_codes() {
        assert_eq!(parse_status(99), GrpcStatus::Unknown);
        assert!(!retriable(GrpcStatus::Unknown));
    }
}
