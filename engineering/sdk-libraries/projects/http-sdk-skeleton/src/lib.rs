//! Minimal HTTP SDK builder + typed errors + retry policy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SdkError { Config(&'static str), Transport(String), Status(u16) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryPolicy { pub max: u32, pub base_ms: u32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub base_url: String,
    pub token: Option<String>,
    pub retry: RetryPolicy,
}

pub struct Builder {
    base_url: Option<String>,
    token: Option<String>,
    retry: RetryPolicy,
}

impl Builder {
    pub fn new() -> Self {
        Self { base_url: None, token: None, retry: RetryPolicy { max: 2, base_ms: 50 } }
    }
    pub fn base_url(mut self, u: &str) -> Self { self.base_url = Some(u.into()); self }
    pub fn token(mut self, t: &str) -> Self { self.token = Some(t.into()); self }
    pub fn retry(mut self, max: u32, base_ms: u32) -> Self { self.retry = RetryPolicy { max, base_ms }; self }
    pub fn build(self) -> Result<Client, SdkError> {
        let base_url = self.base_url.ok_or(SdkError::Config("missing-base-url"))?;
        if !base_url.starts_with("https://") && !base_url.starts_with("http://") {
            return Err(SdkError::Config("bad-base-url"));
        }
        if self.retry.base_ms == 0 { return Err(SdkError::Config("bad-retry")); }
        Ok(Client { base_url, token: self.token, retry: self.retry })
    }
}

pub fn should_retry(err: &SdkError, attempt: u32, policy: &RetryPolicy) -> bool {
    if attempt >= policy.max { return false; }
    matches!(err, SdkError::Transport(_) | SdkError::Status(429) | SdkError::Status(503))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_and_retry() {
        let c = Builder::new().base_url("https://api.example").token("t").build().unwrap();
        assert!(c.base_url.starts_with("https://"));
        assert!(should_retry(&SdkError::Status(429), 0, &c.retry));
        assert!(!should_retry(&SdkError::Status(400), 0, &c.retry));
        assert_eq!(Builder::new().build(), Err(SdkError::Config("missing-base-url")));
    }
}
