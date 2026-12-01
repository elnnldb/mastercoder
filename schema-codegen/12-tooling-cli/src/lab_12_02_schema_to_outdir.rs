//! Lab 12-02 — Schema file → out dir plan (no real FS writes in tests)
//!
//! **WHY:** CLI must map schema + target → concrete output paths.
//! **WORKED EXAMPLE:** Person + rust → `out/src/person.rs`; java → `out/com/example/Person.java`.
//! **HARD MODE:** Rebuild path planner; keep package hygiene.

use crate::lab_12_01_argv_parse::Args;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitPlan {
    pub relative_path: String,
    pub contents: String,
}

pub fn plan_emit(args: &Args, type_name: &str, body: &str) -> Result<EmitPlan, String> {
    match args.target.as_str() {
        "rust" => {
            let file = format!("{}.rs", to_snake(type_name));
            Ok(EmitPlan {
                relative_path: format!("{}/src/{}", args.out_dir, file),
                contents: body.to_string(),
            })
        }
        "java" => Ok(EmitPlan {
            relative_path: format!("{}/com/example/{type_name}.java", args.out_dir),
            contents: body.to_string(),
        }),
        other => Err(format!("unsupported target {other}")),
    }
}

fn to_snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_plan() {
        let a = Args {
            schema: "x.asn1".into(),
            out_dir: "gen".into(),
            target: "rust".into(),
        };
        let p = plan_emit(&a, "Person", "pub struct Person {}").unwrap();
        assert_eq!(p.relative_path, "gen/src/person.rs");
    }

    #[test]
    fn java_plan() {
        let a = Args {
            schema: "x.asn1".into(),
            out_dir: "gen".into(),
            target: "java".into(),
        };
        let p = plan_emit(&a, "Person", "class Person {}").unwrap();
        assert_eq!(p.relative_path, "gen/com/example/Person.java");
    }
}
