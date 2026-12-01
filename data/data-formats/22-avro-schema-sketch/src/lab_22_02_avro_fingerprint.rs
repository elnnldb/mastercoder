//! Lab 22-02 — Schema fingerprint sketch
//!
//! **WHY:** Registries key schemas by fingerprint, not pretty JSON.
//! **WORKED EXAMPLE:** Same fields different order → different fp unless canonicalized.
//! **HARD MODE:** Wipe; canonicalize field order before hashing.

use crate::lab_22_01_avro_schema_parse::RecordSchema;

/// FNV-1a 64-bit sketch over canonical `name|field:type;...` (fields sorted by name).
pub fn fingerprint(schema: &RecordSchema) -> String {
    let mut fields = schema.fields.clone();
    fields.sort_by(|a, b| a.name.cmp(&b.name));
    let mut s = schema.name.clone();
    for f in fields {
        s.push('|');
        s.push_str(&f.name);
        s.push(':');
        s.push_str(&f.ty);
    }
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_22_01_avro_schema_parse::parse_ir;

    #[test]
    fn order_independent() {
        let a = parse_ir("record User id:long email:string").unwrap();
        let b = parse_ir("record User email:string id:long").unwrap();
        assert_eq!(fingerprint(&a), fingerprint(&b));
    }

    #[test]
    fn different_name_differs() {
        let a = parse_ir("record User id:long").unwrap();
        let b = parse_ir("record Account id:long").unwrap();
        assert_ne!(fingerprint(&a), fingerprint(&b));
    }
}
