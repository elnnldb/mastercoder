//! Lab 06-02 — Error source chain
//!
//! # Learn the hard way
//!
//! `Error::source` is the cause chain (like JS `error.cause`). Log the
//! whole chain; users see the outer message only.

use std::fmt;

#[derive(Debug)]
pub struct Inner(pub String);

impl fmt::Display for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for Inner {}

#[derive(Debug)]
pub struct Outer {
    pub msg: String,
    pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl std::error::Error for Outer {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|e| e.as_ref() as &(dyn std::error::Error + 'static))
    }
}

pub fn wrap(msg: &str, inner: Inner) -> Outer {
    Outer {
        msg: msg.into(),
        source: Some(Box::new(inner)),
    }
}

pub fn chain_messages(e: &dyn std::error::Error) -> Vec<String> {
    let mut out = vec![e.to_string()];
    let mut cur = e.source();
    while let Some(s) = cur {
        out.push(s.to_string());
        cur = s.source();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain() {
        let o = wrap("outer", Inner("inner".into()));
        let msgs = chain_messages(&o);
        assert_eq!(msgs, vec!["outer".to_string(), "inner".to_string()]);
    }
}
