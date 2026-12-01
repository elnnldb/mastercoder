//! Lab 13-02 — Unknown version reject
//!
//! **WHY:** Future/unknown versions must not half-apply.
//! **WORKED EXAMPLE:** migrate returns Err on v99.
//! **HARD MODE:** Wipe; rebuild migrate.
//! **FIDELITY:** Fail-closed version dispatch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRecord {
    pub schema_version: u32,
    pub message: Option<String>,
    pub msg: Option<String>,
    pub level: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canonical {
    pub msg: String,
    pub level: String,
    pub schema_version: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrateError {
    UnknownVersion,
    MissingMessage,
}

pub fn migrate(raw: RawRecord) -> Result<Canonical, MigrateError> {
    match raw.schema_version {
        1 => {
            let msg = raw.message.ok_or(MigrateError::MissingMessage)?;
            Ok(Canonical {
                msg,
                level: raw.level,
                schema_version: 2,
            })
        }
        2 => {
            let msg = raw.msg.or(raw.message).ok_or(MigrateError::MissingMessage)?;
            Ok(Canonical {
                msg,
                level: raw.level,
                schema_version: 2,
            })
        }
        _ => Err(MigrateError::UnknownVersion),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown() {
        let raw = RawRecord {
            schema_version: 99,
            message: Some("x".into()),
            msg: None,
            level: "info".into(),
        };
        assert_eq!(migrate(raw), Err(MigrateError::UnknownVersion));
    }

    #[test]
    fn migrates_v1() {
        let raw = RawRecord {
            schema_version: 1,
            message: Some("hi".into()),
            msg: None,
            level: "info".into(),
        };
        let c = migrate(raw).unwrap();
        assert_eq!(c.msg, "hi");
        assert_eq!(c.schema_version, 2);
    }
}
