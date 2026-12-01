//! Lab 15-01 — Generated Rust crate layout sketch
//!
//! **WHY:** Delivery = not just strings; package as a crate consumers can depend on.
//! **WORKED EXAMPLE:** Cargo.toml + src/lib.rs + src/person.rs paths.
//! **HARD MODE:** Rebuild layout; ensure lib.rs mods match files.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateLayout {
    pub files: Vec<(String, String)>, // path, contents
}

pub fn sketch_crate(crate_name: &str, modules: &[(&str, &str)]) -> CrateLayout {
    let mut files = Vec::new();
    files.push((
        "Cargo.toml".into(),
        format!(
            "[package]\nname = \"{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
        ),
    ));
    let mut lib = String::new();
    for (mod_name, body) in modules {
        lib.push_str(&format!("pub mod {mod_name};\n"));
        files.push((format!("src/{mod_name}.rs"), body.to_string()));
    }
    files.push(("src/lib.rs".into(), lib));
    CrateLayout { files }
}

pub fn paths(layout: &CrateLayout) -> Vec<&str> {
    layout.files.iter().map(|(p, _)| p.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        let l = sketch_crate("gen_asn1", &[("person", "pub struct Person {}")]);
        let p = paths(&l);
        assert!(p.contains(&"Cargo.toml"));
        assert!(p.contains(&"src/lib.rs"));
        assert!(p.contains(&"src/person.rs"));
        let lib = l.files.iter().find(|(p, _)| p == "src/lib.rs").unwrap();
        assert!(lib.1.contains("pub mod person;"));
    }
}
