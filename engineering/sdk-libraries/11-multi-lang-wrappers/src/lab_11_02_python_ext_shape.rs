//! Lab 11-02 — Python extension shape as data
//!
//! **WHY:** PyO3 / CPython extensions need a module table: name, methods, docs.
//! Model the shape without linking libpython.
//! **WORKED EXAMPLE:** PyModuleDef-like structure + method flags.
//! **HARD MODE:** rebuild; cite PEP 489 multi-phase init as mindset.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyMethodFlags {
    NoArgs,
    VarArgs,
    Keywords,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyMethod {
    pub name: String,
    pub rust_fn: String,
    pub flags: PyMethodFlags,
    pub doc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyModuleShape {
    pub name: String,
    pub methods: Vec<PyMethod>,
    pub doc: String,
}

pub fn validate_module(m: &PyModuleShape) -> Result<(), String> {
    if m.name.is_empty() || !m.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("bad module name".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    for meth in &m.methods {
        if !seen.insert(meth.name.as_str()) {
            return Err(format!("duplicate method: {}", meth.name));
        }
    }
    Ok(())
}

pub fn method_table_lines(m: &PyModuleShape) -> Vec<String> {
    m.methods
        .iter()
        .map(|meth| {
            format!(
                "{name} -> {rust} [{flags:?}] // {doc}",
                name = meth.name,
                rust = meth.rust_fn,
                flags = meth.flags,
                doc = meth.doc
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_lists() {
        let m = PyModuleShape {
            name: "acme_sdk".into(),
            doc: "Acme SDK".into(),
            methods: vec![
                PyMethod {
                    name: "version".into(),
                    rust_fn: "py_version".into(),
                    flags: PyMethodFlags::NoArgs,
                    doc: "SDK version".into(),
                },
                PyMethod {
                    name: "connect".into(),
                    rust_fn: "py_connect".into(),
                    flags: PyMethodFlags::Keywords,
                    doc: "Connect client".into(),
                },
            ],
        };
        validate_module(&m).unwrap();
        let lines = method_table_lines(&m);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("version"));
    }
}
