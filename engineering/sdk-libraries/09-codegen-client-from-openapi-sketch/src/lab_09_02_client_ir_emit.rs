//! Lab 09-02 — Client IR emit
//!
//! **WHY:** From OpenAPI IR, emit a language-neutral client IR (methods + params)
//! that wrappers (Rust/Java/Python) can target — mindset shared with schema-codegen.
//! **WORKED EXAMPLE:** emit method stubs as structured ClientIr.
//! **HARD MODE:** rebuild; stable ordering by operation_id.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub operation_id: String,
    pub method: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientMethod {
    pub name: String,
    pub http_method: String,
    pub path_template: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIr {
    pub crate_name: String,
    pub methods: Vec<ClientMethod>,
}

pub fn emit_client(crate_name: &str, mut ops: Vec<Operation>) -> ClientIr {
    ops.sort_by(|a, b| a.operation_id.cmp(&b.operation_id));
    let methods = ops
        .into_iter()
        .map(|op| ClientMethod {
            name: op.operation_id,
            http_method: op.method,
            path_template: op.path,
        })
        .collect();
    ClientIr {
        crate_name: crate_name.into(),
        methods,
    }
}

pub fn rust_stub(m: &ClientMethod) -> String {
    format!(
        "pub fn {}(&self) -> Result<(), Error> {{ /* {} {} */ Ok(()) }}",
        to_snake(&m.name),
        m.http_method,
        m.path_template
    )
}

fn to_snake(s: &str) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_sorted_stubs() {
        let ir = emit_client(
            "users_sdk",
            vec![
                Operation {
                    operation_id: "listUsers".into(),
                    method: "GET".into(),
                    path: "/users".into(),
                },
                Operation {
                    operation_id: "getUser".into(),
                    method: "GET".into(),
                    path: "/users/{id}".into(),
                },
            ],
        );
        assert_eq!(ir.methods[0].name, "getUser");
        assert!(rust_stub(&ir.methods[0]).contains("get_user"));
        assert!(rust_stub(&ir.methods[0]).contains("GET /users/{id}"));
    }
}
