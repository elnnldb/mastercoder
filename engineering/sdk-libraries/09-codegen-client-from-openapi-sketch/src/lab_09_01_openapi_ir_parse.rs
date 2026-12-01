//! Lab 09-01 — OpenAPI → IR parse (minimal)
//!
//! **WHY:** Codegen clients start from an IR, not raw YAML strings in templates.
//! Cross-link: `../schema-codegen/` for deeper schema/codegen craft.
//! **WORKED EXAMPLE:** parse a tiny OpenAPI-like table into Operation IR.
//! **HARD MODE:** rebuild; keep IR JSON-serializable mentally.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub location: String, // path | query | header
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub operation_id: String,
    pub method: String,
    pub path: String,
    pub params: Vec<Parameter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenApiIr {
    pub title: String,
    pub version: String,
    pub operations: Vec<Operation>,
}

/// Tiny line format:
/// `OP <METHOD> <path> <operation_id> [param:loc:req,...]`
pub fn parse_ops(title: &str, version: &str, lines: &[&str]) -> OpenApiIr {
    let mut operations = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert!(parts.len() >= 4, "bad op line: {line}");
        assert_eq!(parts[0], "OP");
        let mut params = Vec::new();
        if parts.len() >= 5 {
            for p in parts[4].split(',') {
                if p.is_empty() {
                    continue;
                }
                let bits: Vec<&str> = p.split(':').collect();
                params.push(Parameter {
                    name: bits[0].into(),
                    location: bits.get(1).copied().unwrap_or("query").into(),
                    required: bits.get(2).copied() == Some("req"),
                });
            }
        }
        operations.push(Operation {
            operation_id: parts[3].into(),
            method: parts[1].to_uppercase(),
            path: parts[2].into(),
            params,
        });
    }
    OpenApiIr {
        title: title.into(),
        version: version.into(),
        operations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_get_user() {
        let ir = parse_ops(
            "Users",
            "1.0.0",
            &[
                "OP GET /users/{id} getUser id:path:req",
                "OP GET /users listUsers limit:query:",
            ],
        );
        assert_eq!(ir.operations.len(), 2);
        assert_eq!(ir.operations[0].operation_id, "getUser");
        assert_eq!(ir.operations[0].params[0].location, "path");
        assert!(ir.operations[0].params[0].required);
        assert!(!ir.operations[1].params[0].required);
    }
}
