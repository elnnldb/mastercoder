//! Lab 13-01 — V1→v2 migrate
//!
//! **WHY:** Rename/move fields with an explicit migrator.
//! **WORKED EXAMPLE:** message → msg; set schema_version=2.
//! **HARD MODE:** Wipe; rebuild migrate_v1_to_v2.
//! **FIDELITY:** Field-rename migration sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V1 {
    pub message: String,
    pub level: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2 {
    pub msg: String,
    pub level: String,
    pub schema_version: u32,
}

pub fn migrate_v1_to_v2(v1: V1) -> V2 {
    V2 {
        msg: v1.message,
        level: v1.level,
        schema_version: 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_message_to_msg() {
        let v2 = migrate_v1_to_v2(V1 {
            message: "hello".into(),
            level: "info".into(),
        });
        assert_eq!(v2.msg, "hello");
        assert_eq!(v2.level, "info");
        assert_eq!(v2.schema_version, 2);
    }
}
