//! Lab 03-02 — Error context chain
//!
//! **WHY:** Libraries should add context without erasing the root cause.
//! **WORKED EXAMPLE:** wrap + walk sources (manual chain, no anyhow).
//! **HARD MODE:** rebuild; implement source() correctly.

use std::fmt;

#[derive(Debug)]
pub struct ContextError {
    pub context: String,
    pub source: Option<Box<ContextError>>,
}

impl ContextError {
    pub fn new(context: impl Into<String>) -> Self {
        Self {
            context: context.into(),
            source: None,
        }
    }

    pub fn because(mut self, cause: ContextError) -> Self {
        self.source = Some(Box::new(cause));
        self
    }

    pub fn chain(&self) -> Vec<&str> {
        let mut out = vec![self.context.as_str()];
        let mut cur = self.source.as_deref();
        while let Some(c) = cur {
            out.push(c.context.as_str());
            cur = c.source.as_deref();
        }
        out
    }
}

impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.context)?;
        if let Some(src) = &self.source {
            write!(f, ": {src}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ContextError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|s| s as &(dyn std::error::Error + 'static))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_order_outer_to_inner() {
        let err = ContextError::new("create_user")
            .because(ContextError::new("http_post").because(ContextError::new("dns")));
        assert_eq!(err.chain(), vec!["create_user", "http_post", "dns"]);
        assert!(err.to_string().starts_with("create_user:"));
    }
}
