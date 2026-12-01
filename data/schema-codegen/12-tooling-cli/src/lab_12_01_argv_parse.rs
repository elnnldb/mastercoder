//! Lab 12-01 — Tiny clap-less argv parse
//!
//! **WHY:** Real tools start with argv; avoid heavy CLI deps in teaching labs.
//! **WORKED EXAMPLE:** `--schema a.asn1 --out gen --target rust`.
//! **HARD MODE:** Rebuild; require schema + out.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub schema: String,
    pub out_dir: String,
    pub target: String,
}

pub fn parse_argv(args: &[&str]) -> Result<Args, String> {
    let mut schema = None;
    let mut out_dir = None;
    let mut target = "rust".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i] {
            "--schema" | "-s" => {
                i += 1;
                schema = Some(args.get(i).ok_or("missing --schema value")?.to_string());
            }
            "--out" | "-o" => {
                i += 1;
                out_dir = Some(args.get(i).ok_or("missing --out value")?.to_string());
            }
            "--target" | "-t" => {
                i += 1;
                target = args.get(i).ok_or("missing --target value")?.to_string();
            }
            "--help" | "-h" => return Err("usage: --schema FILE --out DIR [--target rust|java]".into()),
            other => return Err(format!("unknown arg {other}")),
        }
        i += 1;
    }
    Ok(Args {
        schema: schema.ok_or("missing --schema")?,
        out_dir: out_dir.ok_or("missing --out")?,
        target,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ok() {
        let a = parse_argv(&["--schema", "x.asn1", "--out", "gen", "--target", "java"]).unwrap();
        assert_eq!(a.schema, "x.asn1");
        assert_eq!(a.out_dir, "gen");
        assert_eq!(a.target, "java");
    }

    #[test]
    fn missing_schema() {
        assert!(parse_argv(&["--out", "gen"]).is_err());
    }
}
