//! Lab 10-02 — Backfill & constrain
//!
//! **WHY:** Contract phase backfills values then adds NOT NULL / check.
//! **WORKED EXAMPLE:** backfill defaults → set_not_null when no nulls remain.
//! **HARD MODE:** Wipe; rebuild backfill / set_not_null.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractError {
    NullsRemain,
    MissingColumn,
}

pub fn backfill(
    rows: &mut [BTreeMap<String, Option<i64>>],
    col: &str,
    default: i64,
) {
    for r in rows.iter_mut() {
        let e = r.entry(col.to_string()).or_insert(None);
        if e.is_none() {
            *e = Some(default);
        }
    }
}

pub fn set_not_null(
    rows: &[BTreeMap<String, Option<i64>>],
    schema_nullable: &mut bool,
    col: &str,
) -> Result<(), ContractError> {
    for r in rows {
        match r.get(col) {
            None => return Err(ContractError::MissingColumn),
            Some(None) => return Err(ContractError::NullsRemain),
            Some(Some(_)) => {}
        }
    }
    *schema_nullable = false;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backfill_fills_nulls() {
        let mut rows = vec![
            BTreeMap::from([("n".into(), None)]),
            BTreeMap::from([("n".into(), Some(3))]),
        ];
        backfill(&mut rows, "n", 0);
        assert_eq!(rows[0]["n"], Some(0));
        assert_eq!(rows[1]["n"], Some(3));
    }

    #[test]
    fn constrain_ok_after_backfill() {
        let rows = vec![BTreeMap::from([("n".into(), Some(1))])];
        let mut nullable = true;
        set_not_null(&rows, &mut nullable, "n").unwrap();
        assert!(!nullable);
    }

    #[test]
    fn constrain_fails_with_null() {
        let rows = vec![BTreeMap::from([("n".into(), None)])];
        let mut nullable = true;
        assert_eq!(
            set_not_null(&rows, &mut nullable, "n"),
            Err(ContractError::NullsRemain)
        );
        assert!(nullable);
    }
}
