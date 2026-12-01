//! Lab 13-01 — Parameterize
//!
//! **WHY:** Bound parameters keep untrusted values out of the SQL text.
//! **WORKED EXAMPLE:** Prepared statement with $1 placeholders + bind.
//! **HARD MODE:** Wipe; rebuild prepare / bind.
//! **SAFETY:** DEFENSE ONLY — teach parameterization. Never SQLi attack recipes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub sql: String,
    pub placeholders: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub sql: String,
    pub params: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindError {
    ArityMismatch,
}

/// Count `$n` style placeholders (max n).
pub fn prepare(sql: &str) -> Prepared {
    let mut max = 0usize;
    for part in sql.split('$').skip(1) {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<usize>() {
            max = max.max(n);
        }
    }
    Prepared {
        sql: sql.into(),
        placeholders: max,
    }
}

pub fn bind(prep: &Prepared, params: &[&str]) -> Result<Bound, BindError> {
    if params.len() != prep.placeholders {
        return Err(BindError::ArityMismatch);
    }
    Ok(Bound {
        sql: prep.sql.clone(),
        params: params.iter().map(|s| (*s).to_string()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_placeholders() {
        let p = prepare("SELECT * FROM t WHERE id = $1 AND name = $2");
        assert_eq!(p.placeholders, 2);
    }

    #[test]
    fn bind_ok() {
        let p = prepare("SELECT 1 WHERE x = $1");
        let b = bind(&p, &["42"]).unwrap();
        assert_eq!(b.params, vec!["42".to_string()]);
        assert!(b.sql.contains("$1"));
    }

    #[test]
    fn arity_mismatch() {
        let p = prepare("SELECT $1, $2");
        assert_eq!(bind(&p, &["a"]), Err(BindError::ArityMismatch));
    }
}
