//! Lab 00-02 — Unary vs streaming RPC
//!
//! **WHY:** Stream RPCs need backpressure; unary does not share that window model.
//! **WORKED EXAMPLE:** Mode → window / response cardinality gates.
//! **HARD MODE:** Wipe; rebuild mode helpers.
//! Host façade — API shape checklist.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RpcMode { Unary, ClientStream, ServerStream, Bidi }

pub fn needs_window(m: RpcMode) -> bool {
    !matches!(m, RpcMode::Unary)
}

pub fn single_response(m: RpcMode) -> bool {
    matches!(m, RpcMode::Unary | RpcMode::ClientStream)
}

pub fn client_may_stream(m: RpcMode) -> bool {
    matches!(m, RpcMode::ClientStream | RpcMode::Bidi)
}

pub fn server_may_stream(m: RpcMode) -> bool {
    matches!(m, RpcMode::ServerStream | RpcMode::Bidi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unary_no_window() {
        assert!(!needs_window(RpcMode::Unary));
        assert!(single_response(RpcMode::Unary));
        assert!(!client_may_stream(RpcMode::Unary));
        assert!(!server_may_stream(RpcMode::Unary));
    }

    #[test]
    fn bidi_and_server_stream() {
        assert!(needs_window(RpcMode::Bidi));
        assert!(!single_response(RpcMode::Bidi));
        assert!(client_may_stream(RpcMode::Bidi));
        assert!(server_may_stream(RpcMode::ServerStream));
        assert!(single_response(RpcMode::ClientStream));
    }
}
