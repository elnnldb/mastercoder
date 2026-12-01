//! Lab 02-01 — Wrap with context layers
//!
//! **WHY:** Root causes die when libraries return bare strings.
//! **WORKED EXAMPLE:** ContextError chain with source pointers (owned layers).
//! **HARD MODE:** Rebuild; depth-0 wrap rejected.
//!
//! Failure modes: missing-source · context-empty · chain-broken

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub context: String,
    pub cause: Option<Box<Layer>>,
}

impl Layer {
    pub fn leaf(msg: impl Into<String>) -> Self {
        Self {
            context: msg.into(),
            cause: None,
        }
    }

    pub fn wrap(context: impl Into<String>, cause: Layer) -> Result<Self, &'static str> {
        let context = context.into();
        if context.trim().is_empty() {
            return Err("context-empty");
        }
        Ok(Self {
            context,
            cause: Some(Box::new(cause)),
        })
    }

    pub fn depth(&self) -> usize {
        1 + self.cause.as_ref().map(|c| c.depth()).unwrap_or(0)
    }

    pub fn root_message(&self) -> &str {
        match &self.cause {
            Some(c) => c.root_message(),
            None => self.context.as_str(),
        }
    }

    pub fn render(&self) -> String {
        match &self.cause {
            None => self.context.clone(),
            Some(c) => format!("{}: {}", self.context, c.render()),
        }
    }
}

pub fn require_chain(layer: &Layer, min_depth: usize) -> Result<(), &'static str> {
    if layer.depth() < min_depth {
        return Err("missing-source");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_renders() {
        let root = Layer::leaf("connection reset");
        let mid = Layer::wrap("upstream call", root).unwrap();
        let top = Layer::wrap("create_order", mid).unwrap();
        assert_eq!(top.depth(), 3);
        assert_eq!(top.root_message(), "connection reset");
        assert!(top.render().starts_with("create_order:"));
        assert!(require_chain(&top, 2).is_ok());
    }

    #[test]
    fn empty_context_closed() {
        let root = Layer::leaf("x");
        assert_eq!(Layer::wrap("  ", root), Err("context-empty"));
    }

    #[test]
    fn shallow_chain_closed() {
        let leaf = Layer::leaf("only");
        assert_eq!(require_chain(&leaf, 2), Err("missing-source"));
    }
}
