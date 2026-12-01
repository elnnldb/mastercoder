//! Lab 10-02 — cbindgen mental model
//!
//! **WHY:** cbindgen emits C headers from Rust. Modeling the header as data
//! teaches what must stay `extern "C"` and `#[no_mangle]`.
//! **WORKED EXAMPLE:** HeaderFile builder from exported fn descriptors.
//! **HARD MODE:** rebuild; include include-guards.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportFn {
    pub name: String,
    pub ret: String,
    pub args: Vec<(String, String)>, // name, ty
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderFile {
    pub guard: String,
    pub includes: Vec<String>,
    pub functions: Vec<String>,
}

pub fn emit_header(crate_name: &str, fns: &[ExportFn]) -> HeaderFile {
    let guard = format!("{}_H", crate_name.to_uppercase());
    let mut functions = Vec::new();
    for f in fns {
        let args = f
            .args
            .iter()
            .map(|(n, t)| format!("{t} {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        functions.push(format!("{} {}({});", f.ret, f.name, args));
    }
    HeaderFile {
        guard,
        includes: vec!["#include <stdint.h>".into(), "#include <stdbool.h>".into()],
        functions,
    }
}

pub fn render(h: &HeaderFile) -> String {
    let mut out = String::new();
    out.push_str(&format!("#ifndef {}\n#define {}\n", h.guard, h.guard));
    for inc in &h.includes {
        out.push_str(inc);
        out.push('\n');
    }
    out.push('\n');
    for f in &h.functions {
        out.push_str("extern ");
        out.push_str(f);
        out.push('\n');
    }
    out.push_str(&format!("#endif /* {} */\n", h.guard));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_guarded_header() {
        let h = emit_header(
            "acme_ffi",
            &[ExportFn {
                name: "acme_version".into(),
                ret: "uint32_t".into(),
                args: vec![],
            }],
        );
        let s = render(&h);
        assert!(s.contains("#ifndef ACME_FFI_H"));
        assert!(s.contains("extern uint32_t acme_version();"));
        assert!(s.contains("#endif"));
    }
}
