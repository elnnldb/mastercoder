//! Lab 02-01 — Parameterized query defense
//!
//! **WHY:** Never interpolate user input into SQL text; bind parameters.
//! **WORKED EXAMPLE:** SELECT ... WHERE id=? with bound params.
//! **HARD MODE:** Rebuild safe builder; reject unsafe concat paths.
//! DEFENSIVE ONLY — no attack payloads as the learning goal.

use std::collections::HashSet;

fn allowed_tables() -> HashSet<&'static str> {
    HashSet::from(["users", "orders", "products"])
}
fn allowed_columns() -> HashSet<&'static str> {
    HashSet::from(["id", "email", "status", "name"])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundQuery {
    pub sql: String,
    pub params: Vec<String>,
}

#[derive(Debug)]
pub struct QueryDefenseError(pub String);

pub fn select_by_column(table: &str, column: &str, value: &str) -> Result<BoundQuery, QueryDefenseError> {
    if !allowed_tables().contains(table) {
        return Err(QueryDefenseError(format!("table not allowed: {table}")));
    }
    if !allowed_columns().contains(column) {
        return Err(QueryDefenseError(format!("column not allowed: {column}")));
    }
    Ok(BoundQuery {
        sql: format!("SELECT * FROM {table} WHERE {column} = ?"),
        params: vec![value.to_string()],
    })
}

pub fn reject_raw_interpolation(sql_template: &str) -> Result<(), QueryDefenseError> {
    if sql_template.contains('\'') || sql_template.contains('"') {
        return Err(QueryDefenseError("raw quoted literals forbidden in templates".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bound_params() {
        let q = select_by_column("users", "id", "42").unwrap();
        assert_eq!(q.sql, "SELECT * FROM users WHERE id = ?");
        assert_eq!(q.params, vec!["42".to_string()]);
    }

    #[test]
    fn reject_bad_table() {
        assert!(select_by_column("users; DROP TABLE users--", "id", "1").is_err());
    }

    #[test]
    fn reject_interpolation() {
        assert!(reject_raw_interpolation("SELECT * FROM users WHERE id = '1'").is_err());
    }
}
