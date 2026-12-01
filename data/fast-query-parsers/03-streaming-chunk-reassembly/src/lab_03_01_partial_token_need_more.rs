//! Lab 03-01 — Partial token need-more
//!
//! **WHY:** Streaming parsers must not invent EOF mid-token.
//! **WORKED EXAMPLE:** Feed chunks; unfinished string => NeedMore.
//! **HARD MODE:** Wipe; rebuild push.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feed {
    Token(String),
    NeedMore,
    Err(String),
}

#[derive(Debug, Default)]
pub struct StringCarry {
    buf: String,
    in_string: bool,
    escape: bool,
}

impl StringCarry {
    pub fn push(&mut self, chunk: &str) -> Feed {
        for ch in chunk.chars() {
            if !self.in_string {
                if ch.is_whitespace() {
                    continue;
                }
                if ch == '"' {
                    self.in_string = true;
                    self.buf.clear();
                    continue;
                }
                return Feed::Err(format!("unexpected {ch}"));
            }
            if self.escape {
                self.buf.push(ch);
                self.escape = false;
                continue;
            }
            match ch {
                '\\' => self.escape = true,
                '"' => {
                    self.in_string = false;
                    let t = std::mem::take(&mut self.buf);
                    return Feed::Token(t);
                }
                c => self.buf.push(c),
            }
        }
        if self.in_string || self.escape {
            Feed::NeedMore
        } else if self.buf.is_empty() {
            Feed::NeedMore
        } else {
            Feed::NeedMore
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_across_chunks() {
        let mut c = StringCarry::default();
        assert_eq!(c.push("\"he"), Feed::NeedMore);
        assert_eq!(c.push("llo\""), Feed::Token("hello".into()));
    }

    #[test]
    fn escape_across_chunks() {
        let mut c = StringCarry::default();
        assert_eq!(c.push("\"a\\"), Feed::NeedMore);
        assert_eq!(c.push("n\""), Feed::Token("an".into()));
    }
}
