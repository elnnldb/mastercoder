//! Tiny OpenAPI-like fixture → Client IR → Rust stub lines.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Op { pub method: String, pub path: String, pub op_id: String }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIr { pub name: String, pub ops: Vec<Op> }

pub fn parse_fixture(lines: &[&str]) -> Result<ClientIr, &'static str> {
    if lines.is_empty() { return Err("empty"); }
    let mut name = None;
    let mut ops = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        if let Some(n) = line.strip_prefix("name:") {
            name = Some(n.trim().to_string());
            continue;
        }
        // METHOD path op_id
        let parts: Vec<_> = line.split_whitespace().collect();
        if parts.len() != 3 { return Err("bad-op"); }
        let method = parts[0].to_ascii_uppercase();
        if !matches!(method.as_str(), "GET"|"POST"|"PUT"|"DELETE"|"PATCH") { return Err("bad-method"); }
        if !parts[1].starts_with('/') { return Err("bad-path"); }
        ops.push(Op { method, path: parts[1].into(), op_id: parts[2].into() });
    }
    let name = name.ok_or("missing-name")?;
    if ops.is_empty() { return Err("no-ops"); }
    Ok(ClientIr { name, ops })
}

pub fn emit_rust_stub(ir: &ClientIr) -> String {
    let mut s = format!("pub struct {}Client;\nimpl {}Client {{\n", ir.name, ir.name);
    for op in &ir.ops {
        s.push_str(&format!("  pub fn {}(&self) {{ /* {} {} */ }}\n", op.op_id, op.method, op.path));
    }
    s.push('}');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_emit() {
        let ir = parse_fixture(&["name: Pet", "GET /pets list_pets", "POST /pets create_pet"]).unwrap();
        let stub = emit_rust_stub(&ir);
        assert!(stub.contains("list_pets"));
        assert!(stub.contains("create_pet"));
        assert_eq!(parse_fixture(&["GET /x only_two"]), Err("missing-name"));
    }
}
