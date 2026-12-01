//! Lab 08-01 — PEM header parse
//!
//! **WHY:** Certificates and keys travel as PEM. Parsing labels is the first step;
//! use rustls/webpki for real X.509 — this lab only reads armor.
//!
//! **WORKED EXAMPLE:** extract BEGIN/END labels and payload lines.
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemBlock {
    pub label: String,
    pub lines: Vec<String>,
}

pub fn parse_pem(text: &str) -> Result<Vec<PemBlock>, String> {
    let mut blocks = Vec::new();
    let mut label: Option<String> = None;
    let mut buf: Vec<String> = Vec::new();

    for raw in text.lines() {
        let line = raw.trim();
        if let Some(rest) = line.strip_prefix("-----BEGIN ") {
            if let Some(lab) = rest.strip_suffix("-----") {
                label = Some(lab.to_string());
                buf.clear();
                continue;
            }
        }
        if let Some(rest) = line.strip_prefix("-----END ") {
            if let Some(lab) = rest.strip_suffix("-----") {
                match &label {
                    Some(l) if l == lab => {
                        blocks.push(PemBlock {
                            label: l.clone(),
                            lines: buf.clone(),
                        });
                        label = None;
                        buf.clear();
                    }
                    _ => return Err("PEM label mismatch".into()),
                }
                continue;
            }
        }
        if label.is_some() && !line.is_empty() {
            buf.push(line.to_string());
        }
    }
    if label.is_some() {
        return Err("unterminated PEM".into());
    }
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_certificate_block() {
        let pem = "\
-----BEGIN CERTIFICATE-----
MIIB
-----END CERTIFICATE-----
";
        let blocks = parse_pem(pem).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].label, "CERTIFICATE");
        assert_eq!(blocks[0].lines, vec!["MIIB".to_string()]);
    }

    #[test]
    fn mismatch_errors() {
        let pem = "-----BEGIN A-----\nx\n-----END B-----\n";
        assert!(parse_pem(pem).is_err());
    }
}
