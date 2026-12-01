//! Lab 07-02 — Sample line encode
//!
//! **WHY:** Each sample is `name{labels} value` (optional timestamp).
//! **WORKED EXAMPLE:** Encode labeled sample lines.
//! **HARD MODE:** Wipe; rebuild sample encoder.

pub fn encode_sample(name: &str, labels: &str, value: f64) -> String {
    if labels.is_empty() {
        format!("{name} {value}")
    } else {
        format!("{name}{{{labels}}} {value}")
    }
}

pub fn encode_family(
    name: &str,
    help: &str,
    type_token: &str,
    samples: &[(String, f64)],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# HELP {name} {help}\n"));
    out.push_str(&format!("# TYPE {name} {type_token}\n"));
    for (labels, value) in samples {
        out.push_str(&encode_sample(name, labels, *value));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_labeled_sample() {
        assert_eq!(
            encode_sample("http_requests_total", "method=\"GET\"", 42.0),
            "http_requests_total{method=\"GET\"} 42"
        );
    }

    #[test]
    fn encodes_family_block() {
        let text = encode_family(
            "up",
            "1 if up.",
            "gauge",
            &[("".into(), 1.0)],
        );
        assert!(text.contains("# HELP up 1 if up."));
        assert!(text.contains("# TYPE up gauge"));
        assert!(text.contains("up 1\n"));
    }
}
