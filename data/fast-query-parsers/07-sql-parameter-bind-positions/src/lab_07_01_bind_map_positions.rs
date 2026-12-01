//! Lab 07-01 — Bind map positions
//!
//! **WHY:** Bind maps need byte offsets into the original SQL text.
//! **WORKED EXAMPLE:** Find $1, $2 spans without rewriting SQL.
//! **HARD MODE:** Wipe; rebuild find_binds.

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

pub fn find_binds(sql: &str) -> Result<Vec<Bind>, usize> {
    let b = sql.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        if b[i] == b'$' {
            let start = i;
            i += 1;
            if i >= b.len() || !b[i].is_ascii_digit() {
                return Err(start);
            }
            let num_start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let index: u32 = sql[num_start..i].parse().map_err(|_| start)?;
            if index == 0 {
                return Err(start);
            }
            out.push(Bind {
                index,
                span: Span { start, end: i },
            });
            continue;
        }
        i += 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_positions() {
        let sql = "SELECT * FROM t WHERE id = $1 AND n = $2";
        let binds = find_binds(sql).unwrap();
        assert_eq!(binds.len(), 2);
        assert_eq!(binds[0].index, 1);
        assert_eq!(&sql[binds[0].span.start..binds[0].span.end], "$1");
        assert_eq!(&sql[binds[1].span.start..binds[1].span.end], "$2");
    }

    #[test]
    fn rejects_dollar_alone() {
        assert!(find_binds("SELECT $").is_err());
    }
}
