//! Lab 22-01 — Avro-like record schema parse
//!
//! **WHY:** Registry and compatibility gates need structured fields, not opaque JSON blobs.
//! **WORKED EXAMPLE:** {"type":"record","name":"User","fields":[{"name":"id","type":"long"}]}
//! **HARD MODE:** Wipe; support nested record types.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub ty: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordSchema {
    pub name: String,
    pub fields: Vec<Field>,
}

/// Extremely small parser for: record name=X fields=name:type,...
/// Example IR: `record User id:long email:string`
pub fn parse_ir(ir: &str) -> Option<RecordSchema> {
    let mut parts = ir.split_whitespace();
    if parts.next()? != "record" {
        return None;
    }
    let name = parts.next()?.to_string();
    let mut fields = Vec::new();
    for tok in parts {
        let (n, t) = tok.split_once(':')?;
        fields.push(Field { name: n.to_string(), ty: t.to_string() });
    }
    Some(RecordSchema { name, fields })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_user() {
        let s = parse_ir("record User id:long email:string").unwrap();
        assert_eq!(s.name, "User");
        assert_eq!(s.fields.len(), 2);
        assert_eq!(s.fields[0].name, "id");
        assert_eq!(s.fields[0].ty, "long");
    }

    #[test]
    fn reject_non_record() {
        assert!(parse_ir("enum Color RED GREEN").is_none());
    }
}
