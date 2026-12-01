//! Lab 04-01 — Builder pattern + defaults
//!
//! **WHY:** SDKs with many knobs need defaults + progressive disclosure.
//! **WORKED EXAMPLE:** ClientConfig builder with sensible timeouts.
//! **HARD MODE:** blank; rebuild fluent API from tests.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub endpoint: String,
    pub timeout_ms: u64,
    pub user_agent: String,
}

impl ClientConfig {
    pub fn builder(endpoint: impl Into<String>) -> ClientConfigBuilder {
        ClientConfigBuilder {
            endpoint: endpoint.into(),
            timeout_ms: 10_000,
            user_agent: "acme-sdk/0.1".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClientConfigBuilder {
    endpoint: String,
    timeout_ms: u64,
    user_agent: String,
}

impl ClientConfigBuilder {
    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    pub fn user_agent(mut self, ua: impl Into<String>) -> Self {
        self.user_agent = ua.into();
        self
    }

    pub fn build(self) -> ClientConfig {
        ClientConfig {
            endpoint: self.endpoint,
            timeout_ms: self.timeout_ms,
            user_agent: self.user_agent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_apply() {
        let c = ClientConfig::builder("https://api.example").build();
        assert_eq!(c.timeout_ms, 10_000);
        assert!(c.user_agent.starts_with("acme-sdk/"));
    }

    #[test]
    fn overrides() {
        let c = ClientConfig::builder("https://api.example")
            .timeout_ms(1500)
            .user_agent("demo/1")
            .build();
        assert_eq!(c.timeout_ms, 1500);
        assert_eq!(c.user_agent, "demo/1");
    }
}
