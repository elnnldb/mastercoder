//! Lab 13-01 — WebPush / VAPID envelope fields (no crypto forge)
//!
//! **WHY:** Push requests carry endpoint + Authorization envelope (RFC 8030 / VAPID).
//! **WORKED EXAMPLE:** Validate field presence/shape; do **not** forge JWTs/keys.
//! **HARD MODE:** Wipe; rebuild envelope checks only.

pub const MAX_ENDPOINT: usize = 512;
pub const MAX_AUTH: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebPushEnvelope {
    pub endpoint: String,
    pub authorization: String, // e.g. "vapid t=…,k=…" — opaque here
    pub ttl: u32,
    pub content_encoding: String,
}

pub fn validate(env: &WebPushEnvelope) -> bool {
    env.endpoint.starts_with("https://")
        && env.endpoint.len() <= MAX_ENDPOINT
        && env.authorization.to_ascii_lowercase().starts_with("vapid ")
        && env.authorization.len() <= MAX_AUTH
        && !env.content_encoding.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_shaped_envelope() {
        let e = WebPushEnvelope {
            endpoint: "https://push.example/x".into(),
            authorization: "vapid t=opaque.token,k=opaqueKey".into(),
            ttl: 60,
            content_encoding: "aes128gcm".into(),
        };
        assert!(validate(&e));
    }

    #[test]
    fn rejects_non_https_or_non_vapid() {
        let mut e = WebPushEnvelope {
            endpoint: "http://push.example/x".into(),
            authorization: "vapid t=x,k=y".into(),
            ttl: 1,
            content_encoding: "aes128gcm".into(),
        };
        assert!(!validate(&e));
        e.endpoint = "https://push.example/x".into();
        e.authorization = "Bearer nope".into();
        assert!(!validate(&e));
    }
}
