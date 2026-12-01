//! Lab 07-02 — Preserve original text
//!
//! **WHY:** Prepared statements must keep original SQL bytes intact.
//! **WORKED EXAMPLE:** BoundQuery stores Arc/clone of original + bind map.
//! **HARD MODE:** Wipe; rebuild bind_query.

use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bind {
    pub index: u32,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundQuery {
    pub original: Arc<str>,
    pub binds: Vec<Bind>,
}

pub fn bind_query(sql: &str) -> Result<BoundQuery, usize> {
    let b = sql.as_bytes();
    let mut i = 0;
    let mut binds = Vec::new();
    while i < b.len() {
        if b[i] == b'$' {
            let start = i;
            i += 1;
            if i >= b.len() || !b[i].is_ascii_digit() {
                return Err(start);
            }
            let ns = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let index: u32 = sql[ns..i].parse().map_err(|_| start)?;
            binds.push(Bind {
                index,
                span: Span { start, end: i },
            });
            continue;
        }
        i += 1;
    }
    Ok(BoundQuery {
        original: Arc::from(sql),
        binds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_whitespace() {
        let sql = "SELECT  *\nFROM t WHERE id=$1";
        let q = bind_query(sql).unwrap();
        assert_eq!(&*q.original, sql);
        assert_eq!(q.binds[0].index, 1);
        assert_eq!(&q.original[q.binds[0].span.start..q.binds[0].span.end], "$1");
    }
}
