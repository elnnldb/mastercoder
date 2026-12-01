//! Lab 11-01 — Byte to line/col
//!
//! **WHY:** Diagnostics need 1-based line/col from byte offsets.
//! **WORKED EXAMPLE:** Map offset through LF-separated text.
//! **HARD MODE:** Wipe; rebuild offset_to_line_col.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loc {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocErr {
    OutOfRange,
}

pub fn offset_to_line_col(text: &str, offset: usize) -> Result<Loc, LocErr> {
    if offset > text.len() {
        return Err(LocErr::OutOfRange);
    }
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in text.char_indices() {
        if i == offset {
            return Ok(Loc { line, col });
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    if offset == text.len() {
        return Ok(Loc { line, col });
    }
    Err(LocErr::OutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_second_line() {
        let t = "ab\ncde";
        // offset of 'c'
        assert_eq!(offset_to_line_col(t, 3).unwrap(), Loc { line: 2, col: 1 });
        assert_eq!(offset_to_line_col(t, 5).unwrap(), Loc { line: 2, col: 3 });
    }

    #[test]
    fn oob() {
        assert_eq!(offset_to_line_col("a", 2), Err(LocErr::OutOfRange));
    }
}
