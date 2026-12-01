//! Lab 11-02 — Error with offset
//!
//! **WHY:** Parser errors should carry offset + derived line/col.
//! **WORKED EXAMPLE:** Unexpected token diagnostic.
//! **HARD MODE:** Wipe; rebuild diagnose.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub offset: usize,
    pub line: usize,
    pub col: usize,
}

pub fn diagnose(text: &str, offset: usize, message: impl Into<String>) -> Result<Diagnostic, ()> {
    if offset > text.len() {
        return Err(());
    }
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in text.char_indices() {
        if i == offset {
            return Ok(Diagnostic {
                message: message.into(),
                offset,
                line,
                col,
            });
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    if offset == text.len() {
        return Ok(Diagnostic {
            message: message.into(),
            offset,
            line,
            col,
        });
    }
    Err(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unexpected_at() {
        let t = "SELECT a\nFROM";
        let d = diagnose(t, 9, "unexpected FROM").unwrap();
        assert_eq!(d.line, 2);
        assert_eq!(d.col, 1);
        assert_eq!(d.offset, 9);
    }
}
