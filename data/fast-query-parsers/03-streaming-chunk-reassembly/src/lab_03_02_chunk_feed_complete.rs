//! Lab 03-02 — Chunk feed complete
//!
//! **WHY:** Completeness is explicit — finish() fails if still in token.
//! **WORKED EXAMPLE:** Multi-chunk ident reassembly with finish gate.
//! **HARD MODE:** Wipe; rebuild IdentStream.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamErr {
    NeedMore,
    IncompleteAtEnd,
    BadChar(char),
}

#[derive(Debug, Default)]
pub struct IdentStream {
    acc: String,
    started: bool,
}

impl IdentStream {
    pub fn feed(&mut self, chunk: &str) -> Result<Option<String>, StreamErr> {
        for ch in chunk.chars() {
            if !self.started {
                if ch.is_whitespace() {
                    continue;
                }
                if ch.is_ascii_alphabetic() || ch == '_' {
                    self.started = true;
                    self.acc.push(ch);
                    continue;
                }
                return Err(StreamErr::BadChar(ch));
            }
            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.acc.push(ch);
            } else if ch.is_whitespace() {
                let t = std::mem::take(&mut self.acc);
                self.started = false;
                return Ok(Some(t));
            } else {
                return Err(StreamErr::BadChar(ch));
            }
        }
        Ok(None)
    }

    pub fn finish(self) -> Result<Option<String>, StreamErr> {
        if self.started {
            Ok(Some(self.acc))
        } else if self.acc.is_empty() {
            Ok(None)
        } else {
            Err(StreamErr::IncompleteAtEnd)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_ident() {
        let mut s = IdentStream::default();
        assert_eq!(s.feed("pro"), Ok(None));
        assert_eq!(s.feed("ject "), Ok(Some("project".into())));
        assert_eq!(s.finish().unwrap(), None);
    }

    #[test]
    fn finish_yields_tail() {
        let mut s = IdentStream::default();
        assert_eq!(s.feed("status"), Ok(None));
        assert_eq!(s.finish().unwrap(), Some("status".into()));
    }
}
