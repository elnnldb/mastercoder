//! Lab 14-02 — Golden telemetry frames
//!
//! **WHY:** Golden vectors lock parsers — regressions fail CI when framing drifts.
//! **WORKED EXAMPLE:** encode/decode round-trip matches golden bytes.
//! **HARD MODE:** Wipe; add versioned goldens; teach corpus growth.

use std::collections::BTreeMap;

pub fn encode_telemetry(sample: &BTreeMap<&str, f64>) -> Vec<u8> {
    let mut parts = Vec::new();
    for (k, v) in sample {
        let val = if *k == "ts" {
            format!("{}", *v as i64)
        } else {
            format!("{v}")
        };
        parts.push(format!("\"{k}\":{val}"));
    }
    format!("{{{}}}", parts.join(",")).into_bytes()
}

pub fn decode_telemetry(raw: &[u8]) -> BTreeMap<String, f64> {
    let s = std::str::from_utf8(raw).unwrap();
    let inner = s.trim_start_matches('{').trim_end_matches('}');
    let mut out = BTreeMap::new();
    for part in inner.split(',') {
        let (k, v) = part.split_once(':').unwrap();
        let key = k.trim().trim_matches('"').to_string();
        out.insert(key, v.parse().unwrap());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOLDEN: &[u8] = b"{\"temp\":21.5,\"ts\":100}";
    #[test]
    fn golden() {
        let sample = BTreeMap::from([("temp", 21.5), ("ts", 100.0)]);
        assert_eq!(encode_telemetry(&sample), GOLDEN);
        let decoded = decode_telemetry(GOLDEN);
        assert_eq!(decoded["temp"], 21.5);
        assert_eq!(decoded["ts"], 100.0);
    }
}

