//! Lab 10-01 — Add nullable
//!
//! **WHY:** Expand phase adds a nullable column without rewriting all rows strictly.
//! **WORKED EXAMPLE:** Schema step AddNullable; rows get None for new col.
//! **HARD MODE:** Wipe; rebuild add_nullable_column.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub nullable: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Schema {
    pub columns: Vec<Column>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DdlError {
    ColumnExists,
}

pub fn add_nullable_column(schema: &mut Schema, name: &str) -> Result<(), DdlError> {
    if schema.columns.iter().any(|c| c.name == name) {
        return Err(DdlError::ColumnExists);
    }
    schema.columns.push(Column {
        name: name.into(),
        nullable: true,
    });
    Ok(())
}

pub fn expand_row(row: &mut BTreeMap<String, Option<i64>>, col: &str) {
    row.entry(col.to_string()).or_insert(None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_nullable() {
        let mut s = Schema::default();
        add_nullable_column(&mut s, "nickname").unwrap();
        assert_eq!(s.columns.len(), 1);
        assert!(s.columns[0].nullable);
    }

    #[test]
    fn rejects_duplicate() {
        let mut s = Schema::default();
        add_nullable_column(&mut s, "x").unwrap();
        assert_eq!(add_nullable_column(&mut s, "x"), Err(DdlError::ColumnExists));
    }

    #[test]
    fn expand_row_none() {
        let mut row = BTreeMap::new();
        row.insert("id".into(), Some(1));
        expand_row(&mut row, "nickname");
        assert_eq!(row.get("nickname"), Some(&None));
    }
}
