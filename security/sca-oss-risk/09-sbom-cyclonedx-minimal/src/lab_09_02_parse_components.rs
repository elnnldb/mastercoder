//! Lab 09-02 — Parse components[]
//!
//! **WHY:** Consumers must round-trip SBOM component fields for gates.
//! **WORKED EXAMPLE:** Parse first object fields from minimal JSON array sketch.
//! **HARD MODE:** Wipe; rebuild parse_first_component.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: naive field extract — not a JSON library.

use crate::lab_09_01_emit_components::Component;

fn field(obj: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":\"", key);
    let i = obj.find(&needle)? + needle.len();
    let rest = &obj[i..];
    let j = rest.find('"')?;
    Some(rest[..j].to_string())
}

pub fn parse_first_component(arr: &str) -> Option<Component> {
    let start = arr.find('{')?;
    let end = arr.find('}')? + 1;
    let obj = &arr[start..end];
    Some(Component {
        name: field(obj, "name")?,
        version: field(obj, "version")?,
        purl: field(obj, "purl")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_09_01_emit_components::{emit_components, Component};

    #[test]
    fn round_trip() {
        let cs = [Component {
            name: "lodash".into(),
            version: "4.17.21".into(),
            purl: "pkg:npm/lodash@4.17.21".into(),
        }];
        let s = emit_components(&cs);
        let p = parse_first_component(&s).unwrap();
        assert_eq!(p, cs[0]);
    }
}
