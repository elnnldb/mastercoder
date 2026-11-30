//! Lab 01-02 — Structs holding references
//!
//! **WHY:** A struct that stores `&str` is infected with a lifetime parameter. The struct cannot outlive any borrow it holds. That forces callers to keep the backing `String` alive — or you store `String` instead. Hard mistake: trying to return `Tweet` from a function that owns the
//!
//! **WORKED EXAMPLE:** See lab 01-02: `t.summary(), "hello rust"` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub struct Tweet<'a> {
    pub content: &'a str,
    pub reply_to: Option<&'a str>,
}

impl<'a> Tweet<'a> {
    pub fn new(content: &'a str) -> Self {
        Tweet {
            content,
            reply_to: None,
        }
    }

    pub fn with_reply(mut self, reply_to: &'a str) -> Self {
        self.reply_to = Some(reply_to);
        self
    }

    /// Exact format required by tests.
    pub fn summary(&self) -> String {
        match self.reply_to {
            Some(r) => format!("{} (reply to {})", self.content, r),
            None => self.content.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tweet_lifetime() {
        let body = String::from("hello rust");
        let t = Tweet::new(&body);
        assert_eq!(t.summary(), "hello rust");
        let t = t.with_reply("root");
        assert_eq!(t.reply_to, Some("root"));
        assert_eq!(t.summary(), "hello rust (reply to root)");
    }
}
