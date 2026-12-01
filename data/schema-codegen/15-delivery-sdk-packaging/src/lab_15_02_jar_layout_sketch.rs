//! Lab 15-02 — Generated JAR / Maven layout sketch
//!
//! **WHY:** Java delivery needs package dirs + pom coordinates, not a loose .java dump.
//! **WORKED EXAMPLE:** com.example.asn1.Person → src/main/java/com/example/asn1/Person.java.
//! **HARD MODE:** Rebuild path + pom sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JarLayout {
    pub files: Vec<(String, String)>,
}

pub fn sketch_maven(group: &str, artifact: &str, classes: &[(&str, &str)]) -> JarLayout {
    // classes: (FQCN, body)
    let mut files = Vec::new();
    files.push((
        "pom.xml".into(),
        format!(
            "<project><groupId>{group}</groupId><artifactId>{artifact}</artifactId><version>0.1.0</version></project>\n"
        ),
    ));
    for (fqcn, body) in classes {
        let path = format!("src/main/java/{}.java", fqcn.replace('.', "/"));
        files.push((path, body.to_string()));
    }
    JarLayout { files }
}

pub fn class_path(layout: &JarLayout, fqcn: &str) -> Option<String> {
    let expect = format!("src/main/java/{}.java", fqcn.replace('.', "/"));
    layout
        .files
        .iter()
        .find(|(p, _)| *p == expect)
        .map(|(p, _)| p.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_layout() {
        let l = sketch_maven(
            "com.example",
            "gen-asn1",
            &[("com.example.asn1.Person", "package com.example.asn1; public class Person {}")],
        );
        assert!(l.files.iter().any(|(p, _)| p == "pom.xml"));
        assert_eq!(
            class_path(&l, "com.example.asn1.Person").as_deref(),
            Some("src/main/java/com/example/asn1/Person.java")
        );
    }
}
